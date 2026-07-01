//! warden-acp — Agent Client Protocol wire: JSON-RPC-2.0 over stdio, editor<->agent.
//!
//! PORT FROM: coder/acp-go-sdk  (Go, zero-dep, codegen-honest — the protocol peer to MCP)
//!   - connection.go:425-460   RECEIVE side: each notification gets a monotonic enqueue seq
//!   - connection.go:515-539   handleResponse stamps the response with the current watermark
//!   - connection.go:643-660   SendRequest: waitForResponse THEN waitNotificationsUpTo(watermark)
//!   - connection.go:773-830   the BARRIER: block the caller until completedSeq >= watermark
//!   - connection.go:145-364   canonical JSON-RPC id keying: 1 / 1.0 / 1e0 collapse to one key
//! CORPUS VERDICT (../../analysis/coder-org-collection.md §acp, §5.6): ACP defines *where* the
//!   permission prompt goes (its stdio fs+terminal surface is RCE-by-design); warden is *what*
//!   answers it. Two borrowable mechanisms only: the ordered-notification barrier + id keying.
#![allow(dead_code, unused)]

use warden_core::{Result, Verdict};

/// Monotonic enqueue counter over inbound notifications; a response carries the value seen
/// at receive-time as its `watermark`. PORT FROM: connection.go:429 lastEnqueuedNotificationSeq.
pub type NotifySeq = u64;

/// One editor<->agent stdio pipe. Requests block on the notification barrier before returning,
/// so a caller NEVER observes a final result ahead of the streamed updates that caused it.
pub trait AcpConnection: Send + Sync {
    /// Send a JSON-RPC request; wait for its response, THEN drain notifications up to the
    /// response's watermark before handing the result back (causal ordering on one pipe).
    /// PORT FROM: connection.go:643-660 SendRequest.
    fn request(&self, method: &str, params_json: &str) -> Result<String>;

    /// Fire-and-forget notification (no id, no response). PORT FROM: connection.go:568-594.
    fn notify(&self, method: &str, params_json: &str) -> Result<()>;
}

/// The response-scoped barrier. `handleResponse` stamps `watermark = lastEnqueuedNotificationSeq`;
/// the caller then blocks until `completed >= watermark`. PORT FROM: connection.go:773-830.
pub struct NotificationBarrier {
    last_enqueued: NotifySeq,
    completed: NotifySeq,
    // notifyCond condvar + notifyMu mutex + drain timeout ... (expand)
}

impl NotificationBarrier {
    /// Block the calling turn until every notification enqueued before this response has drained.
    /// Fail-closed on peer disconnect / ctx-cancel; watermark 0 returns immediately.
    pub fn wait_up_to(&self, _watermark: NotifySeq) -> Result<()> {
        todo!("port waitNotificationsUpTo: notifyCond.Wait loop while completed < watermark; \
               invariant completed <= last_enqueued (panic on breach), peer-disconnect = Denied")
    }
}

/// Spoof-proof id correlation: `1`, `1.0`, `1e0`, `100e-2` all collapse to one canonical key,
/// so a malicious peer can't forge a distinct-looking id that maps onto a pending request.
/// PORT FROM: connection.go:145-364 canonicalJSONRPCIDKey (string | number | null; no trailing).
pub fn canonical_id_key(_raw_json: &str) -> Result<String> {
    todo!("port canonicalJSONRPCIDKey: decode single JSON value (reject trailing); string -> \
           re-marshal, null -> \"null\", number -> normalize sign/digits/exp10 (strip zeros, \
           bound length) so 1==1.0==1e0; reject non-string/number/null")
}
