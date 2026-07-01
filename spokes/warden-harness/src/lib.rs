//! warden-harness — ONE contract over N coding-agent CLIs (claude · codex · hermes · cursor · …).
//!
//! The adapter that turns "swap or combine harnesses without rewriting" into a trait.
//! A harness backend is NOT modeled verb-by-verb (start/send/stream/stop); it is a single
//! `launch -> session` factory plus a `Recovery` mode declaring HOW a turn is read back.
//!
//! PORT FROM:
//!   - coven  crates/coven-cli/src/harness.rs:47           `HarnessLaunchMode::Stream` — the
//!             long-lived stream-json chokepoint (stdin=NDJSON msgs, stdout=NDJSON events)
//!             + `stream_args`:839 / `continuity_args`:867 (resume/init flag translation)
//!             + `harness_supports_stream_mode`:101 (claude yes · codex no → fall back)
//!   - agentapi lib/screentracker/diff.go:10               `screenDiff` — first-non-matching-line
//!             + trim; the screen-scrape FLOOR that needs zero per-agent code
//!             + lib/screentracker/pty_conversation.go:326 diff vs `screenBeforeLastUserMessage`
//!             + pty_conversation.go:448 `writeStabilize` / :103 `ScreenStabilityLength` (vsync settle)
//!   - omnigent inner/executor.py:518                      `Executor.run_turn -> AsyncIterator[
//!             ExecutorEvent]` — the async-generator contract; :547 `handles_tools_internally()`
//!             is the one load-bearing capability flag (execute-the-tool vs observe-only).
//! CORPUS VERDICT (../../analysis/coder-org-collection.md §2, lines 43-97): harness-abstraction is
//!   a 2-axis SPECTRUM — structured↔screen-scrape × pure-transport↔governance. Rank the recovery
//!   modes best→worst: StreamJson > Pty > ScreenScrape (scrape is the universal, brittle floor).
#![allow(dead_code, unused)]

use warden_core::{HarnessId, Result, SessionId, Verdict};
use std::process::Command;

/// HOW a single turn's output is recovered from the backend — the load-bearing axis.
/// Ordered best→worst: structured stream beats PTY parse beats blind screen-diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recovery {
    /// Long-lived NDJSON process: typed events off stdout (coven `harness.rs:47` Stream).
    /// Only backends whose `harness_supports_stream_mode` is true (claude today).
    StreamJson,
    /// One PTY spawn; parse the CLI's own y/N gates + stream-json off the pty
    /// (coven single-chokepoint `pty_runner.rs:307`; codex `exec` non-interactive).
    Pty,
    /// VT100 screen-scrape: diff the rendered TUI vs the pre-message screen
    /// (agentapi `diff.go:10` + `pty_conversation.go:326`). Universal, zero-integration, brittle.
    ScreenScrape,
}

/// Everything needed to bring up one turn-stream. The daemon (NOT this crate) owns the
/// resulting `Child`; `Harness` only translates this into argv + a `Recovery` promise.
#[derive(Debug, Clone)]
pub struct LaunchReq {
    pub harness: HarnessId,
    pub session: SessionId,
    pub prompt: String,
    /// `None` = first turn (init a resumable id); `Some` = resume that id.
    /// PORT: coven `ConversationHint::{Init,Resume}` (harness.rs:112).
    pub resume: Option<SessionId>,
    pub model: Option<String>,
}

/// A live turn-stream. Wraps the recovery mode so the reader knows which decoder to attach.
/// The event vocabulary (TextChunk/ToolCallRequest/TurnComplete) is warden-core's, shared by
/// all backends — PORT: omnigent `ExecutorEvent` (`executor.py:518`).
pub struct HarnessSession { /* recovery · child handle ref · decoder state ... (expand) */ }

/// ONE contract over every coding-agent CLI. A backend is a `launch` factory, not a verb bag.
/// PORT: omnigent `Executor` (`executor.py:518`) reduced to its irreducible core.
pub trait Harness: Send + Sync {
    /// Which id this backend answers to (`"claude"`, `"codex"`, `"hermes"`, …).
    fn id(&self) -> HarnessId {
        todo!("return the backend's stable harness id")
    }

    /// How this backend's turns are recovered. Callers gate stream requests on this
    /// (coven rejects Stream when `harness_supports_stream_mode` is false → falls to Pty).
    fn recovery(&self) -> Recovery {
        todo!("declare StreamJson (claude) / Pty (codex) / ScreenScrape (any TUI)")
    }

    /// The omnigent crux flag: does the vendor agent RUN its own tools (observe-only), or
    /// must warden execute each `ToolCallRequest`? PORT: `handles_tools_internally()` (executor.py:547).
    fn handles_tools_internally(&self) -> bool {
        todo!("true = SDK/native ran the tool; false = warden dispatches + gates it")
    }

    /// Translate a launch request into an argv the daemon can spawn (program + args),
    /// injecting resume/model/stream flags per this backend's dialect.
    /// PORT: coven `command_parts_for_harness_with_conversation` (harness.rs:656).
    fn build_command(&self, _req: &LaunchReq) -> Result<Command> {
        todo!("port coven arg-builder: stream_args/continuity_args + model flag translation")
    }

    /// Bring up the turn-stream. The daemon owns the child; this attaches the right decoder
    /// (NDJSON reader · pty parser · `screen_diff` scraper) per `recovery()`.
    fn launch(&self, _req: &LaunchReq) -> Result<HarnessSession> {
        todo!("spawn via warden-daemon chokepoint, wrap in the recovery decoder")
    }
}

/// The screen-scrape floor's core primitive, lifted verbatim as intent from agentapi.
/// Returns the newest agent text = lines of `new` absent from the pre-message screen, trimmed.
/// PORT: agentapi `screenDiff` (`diff.go:10-56`); the diff baseline is `screenBeforeLastUserMessage`.
pub fn screen_diff(_pre_message: &str, _now: &str) -> String {
    todo!("port diff.go: first-non-matching-line vs pre-message set, strip empty head/tail")
}
