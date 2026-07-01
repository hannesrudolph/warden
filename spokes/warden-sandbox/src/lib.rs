//! OS sandbox and process-supervision interfaces.
//!
//! TCP readiness polling is implemented. Linux bwrap/seccomp, macOS seatbelt,
//! and process termination are unavailable.

use std::net::{TcpStream, ToSocketAddrs};
use std::process::Command;
use std::thread;
use std::time::Duration;
use warden_core::{Error, Result};

/// Wrap a Command so the child runs confined. Fail-closed: a missing backend
/// binary (bwrap / sandbox-exec) returns Err, NEVER an unwrapped Command.
pub trait Sandbox: Send + Sync {
    fn wrap(&self, cmd: Command) -> Result<Command>;
}

/// Local-process supervision, ported from portabledesktop.
/// waitForPort = exp-backoff+jitter readiness; stop = SIGTERM -> poll -> SIGKILL.
pub trait Supervisor: Send + Sync {
    fn wait_for_port(&self, host: &str, port: u16, timeout: Duration) -> Result<()>;
    fn stop(&self, pid: u32, grace: Duration) -> Result<()>;
}

/// Placeholder for Linux bwrap/namespace/seccomp wrapping.
#[derive(Debug, Default)]
pub struct BwrapSandbox;

impl Sandbox for BwrapSandbox {
    fn wrap(&self, _cmd: Command) -> Result<Command> {
        Err(Error::NotImplemented(
            "bwrap, namespace, and seccomp command wrapping",
        ))
    }
}

/// Placeholder for macOS seatbelt profile wrapping.
#[derive(Debug, Default)]
pub struct SeatbeltSandbox;

impl Sandbox for SeatbeltSandbox {
    fn wrap(&self, _cmd: Command) -> Result<Command> {
        Err(Error::NotImplemented(
            "macOS seatbelt profile generation and command wrapping",
        ))
    }
}

/// Local readiness and process supervisor.
#[derive(Debug, Default)]
pub struct LocalSupervisor;

impl Supervisor for LocalSupervisor {
    fn wait_for_port(&self, host: &str, port: u16, timeout: Duration) -> Result<()> {
        if host.trim().is_empty() || timeout.is_zero() {
            return Err(Error::InvalidInput(
                "host and non-zero timeout are required".to_owned(),
            ));
        }

        let addresses: Vec<_> = (host, port).to_socket_addrs()?.collect();
        if addresses.is_empty() {
            return Err(Error::InvalidInput(
                "host did not resolve to an address".to_owned(),
            ));
        }

        let deadline = std::time::Instant::now()
            .checked_add(timeout)
            .ok_or_else(|| Error::Timeout("port readiness deadline overflow".to_owned()))?;
        let mut backoff = Duration::from_millis(50);

        loop {
            for address in &addresses {
                let remaining = deadline
                    .checked_duration_since(std::time::Instant::now())
                    .ok_or_else(|| {
                        Error::Timeout(format!("waiting for {host}:{port} to accept connections"))
                    })?;
                let connect_timeout = remaining.min(Duration::from_millis(200));
                if TcpStream::connect_timeout(address, connect_timeout).is_ok() {
                    return Ok(());
                }
            }

            let remaining = deadline
                .checked_duration_since(std::time::Instant::now())
                .ok_or_else(|| {
                    Error::Timeout(format!("waiting for {host}:{port} to accept connections"))
                })?;
            let sleep_for = remaining.min(backoff);
            thread::sleep(sleep_for);
            backoff = (backoff * 2).min(Duration::from_millis(500));
        }
    }

    fn stop(&self, _pid: u32, _grace: Duration) -> Result<()> {
        Err(Error::NotImplemented(
            "cross-platform SIGTERM to SIGKILL process supervision",
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::time::Duration;

    use super::{LocalSupervisor, Supervisor};

    #[test]
    fn readiness_succeeds_for_a_listening_port() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind test listener");
        let port = listener.local_addr().expect("listener address").port();

        LocalSupervisor
            .wait_for_port("127.0.0.1", port, Duration::from_secs(1))
            .expect("listening port should be ready");
    }

    #[test]
    fn readiness_times_out_for_a_closed_port() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("reserve test port");
        let port = listener.local_addr().expect("listener address").port();
        drop(listener);

        assert!(LocalSupervisor
            .wait_for_port("127.0.0.1", port, Duration::from_millis(30))
            .is_err());
    }
}
