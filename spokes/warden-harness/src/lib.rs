//! Common coding-agent harness interface.
//!
//! Implementors must provide every behavior explicitly. The trait does not
//! contain panic defaults that can accidentally ship.

use std::collections::HashSet;
use std::fmt;
use std::process::Command;

use warden_core::{HarnessId, Result, SessionId};

const MAX_SCREEN_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recovery {
    StreamJson,
    Pty,
    ScreenScrape,
}

#[derive(Clone)]
pub struct LaunchReq {
    pub harness: HarnessId,
    pub session: SessionId,
    pub prompt: String,
    pub resume: Option<SessionId>,
    pub model: Option<String>,
}

impl fmt::Debug for LaunchReq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LaunchReq")
            .field("harness", &self.harness)
            .field("session", &self.session)
            .field("prompt", &"<redacted>")
            .field("resume", &self.resume)
            .field("model", &self.model)
            .finish()
    }
}

#[derive(Debug)]
pub struct HarnessSession {
    recovery: Recovery,
}

impl HarnessSession {
    pub const fn new(recovery: Recovery) -> Self {
        Self { recovery }
    }

    pub const fn recovery(&self) -> Recovery {
        self.recovery
    }
}

pub trait Harness: Send + Sync {
    fn id(&self) -> HarnessId;
    fn recovery(&self) -> Recovery;
    fn handles_tools_internally(&self) -> bool;
    fn build_command(&self, request: &LaunchReq) -> Result<Command>;
    fn launch(&self, request: &LaunchReq) -> Result<HarnessSession>;
}

/// Screen-scrape fallback lifted from agentapi's intent.
///
/// Returns lines beginning at the first line in `now` that did not appear in
/// the pre-message snapshot. This is intentionally a brittle fallback and must
/// not be treated as a structured event stream.
pub fn screen_diff(pre_message: &str, now: &str) -> String {
    if pre_message.len() > MAX_SCREEN_BYTES || now.len() > MAX_SCREEN_BYTES {
        return String::new();
    }

    let previous: HashSet<_> = pre_message.lines().collect();
    let current: Vec<_> = now.lines().collect();
    let start = current
        .iter()
        .position(|line| !previous.contains(line))
        .unwrap_or(current.len());
    current[start..].join("\n").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::{screen_diff, LaunchReq};
    use warden_core::{HarnessId, SessionId};

    #[test]
    fn screen_diff_returns_only_new_tail_lines() {
        let before = "header\nuser: hello\nstatus: working";
        let now = "header\nuser: hello\nstatus: working\nagent: done\n";
        assert_eq!(screen_diff(before, now), "agent: done");
    }

    #[test]
    fn identical_screens_have_no_diff() {
        assert_eq!(screen_diff("same\nscreen", "same\nscreen"), "");
    }

    #[test]
    fn empty_baseline_returns_trimmed_screen() {
        assert_eq!(screen_diff("", "\nagent response\n"), "agent response");
    }

    #[test]
    fn launch_request_debug_output_redacts_prompts() {
        let request = LaunchReq {
            harness: HarnessId("codex".to_owned()),
            session: SessionId("session-1".to_owned()),
            prompt: "private customer prompt".to_owned(),
            resume: None,
            model: Some("model".to_owned()),
        };

        let rendered = format!("{request:?}");
        assert!(rendered.contains("<redacted>"));
        assert!(!rendered.contains("private customer prompt"));
    }

    #[test]
    fn oversized_screens_fail_closed() {
        assert_eq!(screen_diff("", &"x".repeat(1024 * 1024 + 1)), "");
    }
}
