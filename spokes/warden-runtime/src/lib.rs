//! Execution-environment backend interfaces.
//!
//! Provider implementations are intentionally unavailable until their
//! isolation and lifecycle behavior can be tested end to end.

use std::collections::HashMap;
use std::fmt;
use std::process::Child;

use warden_core::{Error, HarnessId, Result, SessionId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// No isolation. Use only with an explicit unwarded execution decision.
    Local,
    Docker,
    Devcontainer,
    Ssh,
    CoderWorkspace,
    Daytona,
}

/// Declarative request for an execution environment.
#[derive(Clone)]
pub struct RunSpec {
    pub session: SessionId,
    pub harness: HarnessId,
    pub backend: Backend,
    pub project_path: String,
    pub workspace_name: String,
    /// Environment values may contain credentials and are redacted from `Debug`.
    pub env: HashMap<String, String>,
}

impl fmt::Debug for RunSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut env_keys: Vec<_> = self.env.keys().collect();
        env_keys.sort_unstable();
        f.debug_struct("RunSpec")
            .field("session", &self.session)
            .field("harness", &self.harness)
            .field("backend", &self.backend)
            .field("project_path", &self.project_path)
            .field("workspace_name", &self.workspace_name)
            .field("env_keys", &env_keys)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunHandle {
    pub backend: Backend,
    pub workspace_path: String,
}

pub trait Runtime: Send + Sync {
    fn spawn(&self, spec: &RunSpec) -> Result<RunHandle>;

    fn exec(&self, _handle: &RunHandle, _command: &str) -> Result<Child> {
        Err(Error::NotImplemented("runtime command execution transport"))
    }

    fn ensure_ready(&self, _handle: &RunHandle) -> Result<()> {
        Err(Error::NotImplemented("runtime backend readiness checks"))
    }
}

pub struct RuntimeFactory;

impl RuntimeFactory {
    pub fn create(_backend: &Backend) -> Result<Box<dyn Runtime>> {
        Err(Error::NotImplemented(
            "runtime backend factory and provider implementations",
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{Backend, RunSpec};
    use warden_core::{HarnessId, SessionId};

    #[test]
    fn debug_output_redacts_environment_values() {
        let spec = RunSpec {
            session: SessionId("session-1".to_owned()),
            harness: HarnessId("codex".to_owned()),
            backend: Backend::Local,
            project_path: "/repo".to_owned(),
            workspace_name: "workspace".to_owned(),
            env: HashMap::from([("API_KEY".to_owned(), "super-secret".to_owned())]),
        };

        let rendered = format!("{spec:?}");
        assert!(rendered.contains("API_KEY"));
        assert!(!rendered.contains("super-secret"));
    }
}
