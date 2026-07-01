//! warden-core — the shared vocabulary of the substrate.
//! Every other crate speaks these types. Keep it std-only and stable.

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
#[derive(Debug, Clone, PartialEq, Eq)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRequest {
    pub session: SessionId,
    pub familiar: FamiliarId,
    pub kind: ActionKind,
}

#[derive(Clone, PartialEq, Eq)]
pub enum ActionKind {
    ToolCall { name: String, args_json: String },
    Egress { host: String },
    Spend { amount_cents: u64, currency: String },
}

impl fmt::Debug for ActionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ToolCall { name, args_json: _ } => f
                .debug_struct("ToolCall")
                .field("name", name)
                .field("args_json", &"<redacted>")
                .finish(),
            Self::Egress { host } => f.debug_struct("Egress").field("host", host).finish(),
            Self::Spend {
                amount_cents,
                currency,
            } => f
                .debug_struct("Spend")
                .field("amount_cents", amount_cents)
                .field("currency", currency)
                .finish(),
        }
    }
}

/// Whether a launch must pass through the containment stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    /// Policy, sandbox, and egress are mandatory.
    Warded,
    /// Explicit compatibility escape hatch. This performs a plain spawn.
    Unwarded,
}

/// Chokepoint configuration. The secure default is warded execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WardedConfig {
    pub execution_mode: ExecutionMode,
}

impl Default for WardedConfig {
    fn default() -> Self {
        Self {
            execution_mode: ExecutionMode::Warded,
        }
    }
}

impl WardedConfig {
    pub fn is_warded(&self) -> bool {
        self.execution_mode == ExecutionMode::Warded
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Denied(String),
    InvalidInput(String),
    NotImplemented(&'static str),
    Timeout(String),
    Io(std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Denied(r) => write!(f, "denied: {r}"),
            Error::InvalidInput(r) => write!(f, "invalid input: {r}"),
            Error::NotImplemented(w) => write!(f, "not implemented: {w}"),
            Error::Timeout(w) => write!(f, "timed out: {w}"),
            Error::Io(e) => write!(f, "io: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

#[cfg(test)]
mod tests {
    use super::{ActionKind, ExecutionMode, WardedConfig};

    #[test]
    fn execution_is_warded_by_default() {
        let config = WardedConfig::default();
        assert_eq!(config.execution_mode, ExecutionMode::Warded);
        assert!(config.is_warded());
    }

    #[test]
    fn tool_arguments_are_redacted_from_debug_output() {
        let action = ActionKind::ToolCall {
            name: "shell".to_owned(),
            args_json: r#"{"token":"super-secret"}"#.to_owned(),
        };

        let rendered = format!("{action:?}");
        assert!(rendered.contains("shell"));
        assert!(rendered.contains("<redacted>"));
        assert!(!rendered.contains("super-secret"));
    }
}
