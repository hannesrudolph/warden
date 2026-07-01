//! warden-acp - Agent Client Protocol wire helpers.
//!
//! The two implemented mechanisms are JSON-RPC id canonicalization and the
//! ordered-notification barrier. The transport itself remains an interface.

use std::collections::BTreeSet;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::Value;
use warden_core::{Error, Result};

const DEFAULT_MAX_PENDING_NOTIFICATIONS: usize = 4096;

/// Monotonic enqueue counter over inbound notifications.
pub type NotifySeq = u64;

/// One editor-to-agent stdio pipe.
pub trait AcpConnection: Send + Sync {
    fn request(&self, method: &str, params_json: &str) -> Result<String>;
    fn notify(&self, method: &str, params_json: &str) -> Result<()>;
}

#[derive(Debug)]
struct BarrierState {
    last_enqueued: NotifySeq,
    completed_through: NotifySeq,
    completed_out_of_order: BTreeSet<NotifySeq>,
    disconnected: bool,
}

/// Response-scoped ordering barrier.
///
/// A response is stamped with `watermark()`. The caller waits until all
/// notifications through that sequence complete, including gaps caused by
/// out-of-order worker completion.
#[derive(Debug)]
pub struct NotificationBarrier {
    state: Mutex<BarrierState>,
    changed: Condvar,
    wait_timeout: Duration,
    max_pending: usize,
}

impl NotificationBarrier {
    pub fn new(wait_timeout: Duration) -> Result<Self> {
        Self::with_limit(wait_timeout, DEFAULT_MAX_PENDING_NOTIFICATIONS)
    }

    pub fn with_limit(wait_timeout: Duration, max_pending: usize) -> Result<Self> {
        if wait_timeout.is_zero() || max_pending == 0 {
            return Err(Error::InvalidInput(
                "notification wait timeout and pending limit must be non-zero".to_owned(),
            ));
        }

        Ok(Self {
            state: Mutex::new(BarrierState {
                last_enqueued: 0,
                completed_through: 0,
                completed_out_of_order: BTreeSet::new(),
                disconnected: false,
            }),
            changed: Condvar::new(),
            wait_timeout,
            max_pending,
        })
    }

    /// Reserve and return the next enqueue sequence.
    pub fn enqueue(&self) -> Result<NotifySeq> {
        let mut state = self.lock_state()?;
        if state.disconnected {
            return Err(Error::Denied("ACP peer is disconnected".to_owned()));
        }
        let pending = state.last_enqueued - state.completed_through;
        let max_pending = u64::try_from(self.max_pending).unwrap_or(u64::MAX);
        if pending >= max_pending {
            return Err(Error::Denied(format!(
                "ACP pending notification limit ({}) reached",
                self.max_pending
            )));
        }
        state.last_enqueued = state
            .last_enqueued
            .checked_add(1)
            .ok_or_else(|| Error::Denied("notification sequence exhausted".to_owned()))?;
        Ok(state.last_enqueued)
    }

    /// Current receive-side watermark to stamp onto a response.
    pub fn watermark(&self) -> Result<NotifySeq> {
        Ok(self.lock_state()?.last_enqueued)
    }

    /// Mark one notification complete.
    pub fn mark_completed(&self, sequence: NotifySeq) -> Result<()> {
        let mut state = self.lock_state()?;
        if sequence == 0 || sequence > state.last_enqueued {
            return Err(Error::InvalidInput(format!(
                "notification sequence {sequence} was not enqueued"
            )));
        }
        if sequence <= state.completed_through {
            return Ok(());
        }

        state.completed_out_of_order.insert(sequence);
        loop {
            let next = state.completed_through + 1;
            if !state.completed_out_of_order.remove(&next) {
                break;
            }
            state.completed_through = next;
        }
        self.changed.notify_all();
        Ok(())
    }

    /// Wake waiters and fail them closed after a peer disconnect.
    pub fn disconnect(&self) -> Result<()> {
        let mut state = self.lock_state()?;
        state.disconnected = true;
        self.changed.notify_all();
        Ok(())
    }

    /// Block until every notification through `watermark` has completed.
    pub fn wait_up_to(&self, watermark: NotifySeq) -> Result<()> {
        if watermark == 0 {
            return Ok(());
        }

        let deadline = Instant::now()
            .checked_add(self.wait_timeout)
            .ok_or_else(|| Error::Timeout("notification deadline overflow".to_owned()))?;
        let mut state = self.lock_state()?;
        if watermark > state.last_enqueued {
            return Err(Error::InvalidInput(format!(
                "watermark {watermark} exceeds last enqueued sequence {}",
                state.last_enqueued
            )));
        }

        while state.completed_through < watermark {
            if state.disconnected {
                return Err(Error::Denied(
                    "ACP peer disconnected before notifications drained".to_owned(),
                ));
            }

            let remaining = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(|| {
                    Error::Timeout(format!("waiting for notification watermark {watermark}"))
                })?;
            let (next_state, timed_out) = self
                .changed
                .wait_timeout(state, remaining)
                .map_err(|_| Error::Denied("notification barrier mutex poisoned".to_owned()))?;
            state = next_state;
            if timed_out.timed_out() && state.completed_through < watermark {
                return Err(Error::Timeout(format!(
                    "waiting for notification watermark {watermark}"
                )));
            }
        }

        Ok(())
    }

    fn lock_state(&self) -> Result<MutexGuard<'_, BarrierState>> {
        self.state
            .lock()
            .map_err(|_| Error::Denied("notification barrier mutex poisoned".to_owned()))
    }
}

/// Spoof-proof JSON-RPC id correlation.
///
/// Numeric spellings with equal mathematical values collapse to one key:
/// `1`, `1.0`, `1e0`, and `100e-2` are identical. Strings remain distinct
/// from numbers, trailing JSON is rejected, and exponent/input sizes are bounded.
pub fn canonical_id_key(raw_json: &str) -> Result<String> {
    let raw = raw_json.trim();
    if raw.is_empty() || raw.len() > 1024 {
        return Err(Error::InvalidInput(
            "JSON-RPC id must be between 1 and 1024 bytes".to_owned(),
        ));
    }

    let value: Value = serde_json::from_str(raw)
        .map_err(|error| Error::InvalidInput(format!("invalid JSON-RPC id: {error}")))?;
    match value {
        Value::Null => Ok("null".to_owned()),
        Value::String(value) => serde_json::to_string(&value)
            .map_err(|error| Error::InvalidInput(format!("invalid string id: {error}"))),
        Value::Number(_) => canonical_number(raw),
        Value::Bool(_) | Value::Array(_) | Value::Object(_) => Err(Error::InvalidInput(
            "JSON-RPC id must be a string, number, or null".to_owned(),
        )),
    }
}

fn canonical_number(raw: &str) -> Result<String> {
    let (negative, unsigned) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw),
    };
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(index) => {
            let parsed = unsigned[index + 1..].parse::<i64>().map_err(|_| {
                Error::InvalidInput("JSON-RPC numeric id exponent is too large".to_owned())
            })?;
            (&unsigned[..index], parsed)
        }
        None => (unsigned, 0),
    };
    if exponent.unsigned_abs() > 1_000_000 {
        return Err(Error::InvalidInput(
            "JSON-RPC numeric id exponent exceeds the supported bound".to_owned(),
        ));
    }

    let (integer, fraction) = match mantissa.split_once('.') {
        Some(parts) => parts,
        None => (mantissa, ""),
    };
    let mut digits = String::with_capacity(integer.len() + fraction.len());
    digits.push_str(integer);
    digits.push_str(fraction);

    let first_non_zero = digits
        .bytes()
        .position(|byte| byte != b'0')
        .unwrap_or(digits.len());
    if first_non_zero == digits.len() {
        return Ok("n:0e0".to_owned());
    }
    digits.drain(..first_non_zero);

    let fraction_len = i64::try_from(fraction.len())
        .map_err(|_| Error::InvalidInput("numeric id is too long".to_owned()))?;
    let mut exponent10 = exponent
        .checked_sub(fraction_len)
        .ok_or_else(|| Error::InvalidInput("numeric id exponent underflow".to_owned()))?;
    while digits.ends_with('0') {
        digits.pop();
        exponent10 = exponent10
            .checked_add(1)
            .ok_or_else(|| Error::InvalidInput("numeric id exponent overflow".to_owned()))?;
    }

    let sign = if negative { "-" } else { "" };
    Ok(format!("n:{sign}{digits}e{exponent10}"))
}

#[cfg(test)]
mod tests {
    use std::sync::{mpsc, Arc};
    use std::thread;
    use std::time::Duration;

    use super::{canonical_id_key, NotificationBarrier};

    #[test]
    fn numeric_ids_collapse_to_one_key() {
        let expected = canonical_id_key("1").expect("valid id");
        for variant in ["1.0", "1e0", "100e-2", "0.01e2"] {
            assert_eq!(
                canonical_id_key(variant).expect("valid equivalent id"),
                expected
            );
        }
    }

    #[test]
    fn canonical_ids_reject_trailing_data_and_invalid_types() {
        assert!(canonical_id_key("1 true").is_err());
        assert!(canonical_id_key("true").is_err());
        assert!(canonical_id_key("[]").is_err());
        assert!(canonical_id_key("1e1000001").is_err());
    }

    #[test]
    fn string_and_number_ids_cannot_collide() {
        assert_ne!(
            canonical_id_key(r#""n:1e0""#).expect("valid string id"),
            canonical_id_key("1").expect("valid numeric id")
        );
    }

    #[test]
    fn barrier_waits_for_contiguous_completion() {
        let barrier =
            Arc::new(NotificationBarrier::new(Duration::from_secs(1)).expect("valid timeout"));
        let first = barrier.enqueue().expect("first enqueue");
        let second = barrier.enqueue().expect("second enqueue");
        let watermark = barrier.watermark().expect("watermark");
        assert_eq!(watermark, second);

        let (sender, receiver) = mpsc::channel();
        let waiter = Arc::clone(&barrier);
        let thread = thread::spawn(move || {
            sender
                .send(waiter.wait_up_to(watermark))
                .expect("receiver should remain connected");
        });

        barrier
            .mark_completed(second)
            .expect("out-of-order completion is tracked");
        thread::sleep(Duration::from_millis(20));
        assert!(receiver.try_recv().is_err());

        barrier
            .mark_completed(first)
            .expect("first completion closes the gap");
        assert!(receiver
            .recv_timeout(Duration::from_secs(1))
            .expect("waiter should complete")
            .is_ok());
        thread.join().expect("waiter thread should join");
    }

    #[test]
    fn disconnect_fails_waiters_closed() {
        let barrier = NotificationBarrier::new(Duration::from_secs(1)).expect("valid timeout");
        let watermark = barrier.enqueue().expect("enqueue");
        barrier.disconnect().expect("disconnect");
        assert!(barrier.wait_up_to(watermark).is_err());
    }

    #[test]
    fn pending_notification_count_is_bounded() {
        let barrier =
            NotificationBarrier::with_limit(Duration::from_secs(1), 1).expect("valid limit");
        barrier.enqueue().expect("first enqueue");
        assert!(barrier.enqueue().is_err());
    }
}
