//! warden-core — the shared vocabulary of the substrate.
//! Every other crate speaks these types. Keep it std-only and stable.
#![allow(dead_code, unused)]

use std::fmt;

/// One agent turn-stream.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionId(pub String);

/// Portable, first-class agent identity (the "familiar").
/// PORT FROM: coven familiar contract — the one governance item OpenCoven already ships.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FamiliarId(pub String);

/// Which coding-agent backend a session drives (claude, codex, hermes, ...).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HarnessId(pub String);

/// The fail-closed tri-state verdict EVERY gate returns.
/// Only `Allow` proceeds; `Deny` and `Ask` both halt. Default posture is Deny.
#[derive(Debug, Clone)]
pub enum Verdict {
    Allow,
    Deny { reason: String },
    Ask { prompt: String },
}

impl Verdict {
    /// Fail closed: anything not explicitly `Allow` does not proceed.
    pub fn is_allowed(&self) -> bool {
        matches!(self, Verdict::Allow)
    }
}

/// A thing to be gated: a tool call, an outbound host, a spend, ...
#[derive(Debug, Clone)]
pub struct ActionRequest {
    pub session: SessionId,
    pub familiar: FamiliarId,
    pub kind: ActionKind,
}

#[derive(Debug, Clone)]
pub enum ActionKind {
    ToolCall { name: String, args_json: String },
    Egress { host: String },
    Spend { amount_cents: u64, currency: String },
    // ...grows as subsystems land.
}

/// The opt-in switch. Default OFF = coven's delegation-first stance is unchanged;
/// ON = the chokepoint attaches policy + egress + sandbox.
/// PORT FROM: opencoven-bridge-plan.md — `warded_execution: bool` (default false).
#[derive(Debug, Clone, Default)]
pub struct WardedConfig {
    pub warded_execution: bool,
    // sandbox profile · egress allowlist ref · policy bundle ref ... (expand)
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Denied(String),
    NotImplemented(&'static str),
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Denied(r) => write!(f, "denied: {r}"),
            Error::NotImplemented(w) => write!(f, "not implemented: {w}"),
            Error::Io(e) => write!(f, "io: {e}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self { Error::Io(e) }
}
