//! The single process-spawn chokepoint for warden.

use std::process::{Child, Command};

use warden_core::{ActionRequest, Error, Result, Verdict, WardedConfig};
use warden_egress::EgressJail;
use warden_policy::PolicyEngine;
use warden_sandbox::Sandbox;

/// Spawn a harness process through the one supported execution path.
///
/// Warded mode evaluates policy before invoking the sandbox and egress jail.
/// `Ask` halts just like `Deny`; a separate approval flow must retry with a
/// one-time policy grant. Unwarded execution is an explicit compatibility mode.
pub fn spawn_command(
    config: &WardedConfig,
    policy: &dyn PolicyEngine,
    sandbox: &dyn Sandbox,
    egress: &dyn EgressJail,
    request: &ActionRequest,
    command: Command,
) -> Result<Child> {
    if !config.is_warded() {
        let mut command = command;
        return command.spawn().map_err(Error::from);
    }

    match policy.evaluate(request) {
        Verdict::Allow => {
            let mut command = sandbox.wrap(command)?;
            egress.spawn_jailed(&mut command)
        }
        Verdict::Ask { prompt } => Err(Error::Denied(format!(
            "approval required before execution: {prompt}"
        ))),
        Verdict::Deny { reason } => Err(Error::Denied(reason)),
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };

    use super::spawn_command;
    use warden_core::{
        ActionKind, ActionRequest, ExecutionMode, FamiliarId, Result, SessionId, Verdict,
        WardedConfig,
    };
    use warden_egress::EgressJail;
    use warden_policy::PolicyEngine;
    use warden_sandbox::Sandbox;

    struct StaticPolicy(Verdict);

    impl PolicyEngine for StaticPolicy {
        fn evaluate(&self, _req: &ActionRequest) -> Verdict {
            self.0.clone()
        }
    }

    struct RecordingSandbox(Arc<AtomicBool>);

    impl Sandbox for RecordingSandbox {
        fn wrap(&self, command: Command) -> Result<Command> {
            self.0.store(true, Ordering::SeqCst);
            Ok(command)
        }
    }

    struct RecordingEgress(Arc<AtomicBool>);

    impl EgressJail for RecordingEgress {
        fn spawn_jailed(&self, command: &mut Command) -> Result<std::process::Child> {
            self.0.store(true, Ordering::SeqCst);
            Ok(command.spawn()?)
        }
    }

    fn request() -> ActionRequest {
        ActionRequest {
            session: SessionId("session-1".to_owned()),
            familiar: FamiliarId("familiar-1".to_owned()),
            kind: ActionKind::ToolCall {
                name: "test".to_owned(),
                args_json: "{}".to_owned(),
            },
        }
    }

    fn successful_command() -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", "exit 0"]);
        command
    }

    #[test]
    fn deny_never_reaches_containment_or_spawn() {
        let sandbox_called = Arc::new(AtomicBool::new(false));
        let egress_called = Arc::new(AtomicBool::new(false));
        let result = spawn_command(
            &WardedConfig::default(),
            &StaticPolicy(Verdict::Deny {
                reason: "blocked".to_owned(),
            }),
            &RecordingSandbox(Arc::clone(&sandbox_called)),
            &RecordingEgress(Arc::clone(&egress_called)),
            &request(),
            successful_command(),
        );

        assert!(result.is_err());
        assert!(!sandbox_called.load(Ordering::SeqCst));
        assert!(!egress_called.load(Ordering::SeqCst));
    }

    #[test]
    fn ask_halts_until_a_separate_approval_flow_grants_access() {
        let sandbox_called = Arc::new(AtomicBool::new(false));
        let egress_called = Arc::new(AtomicBool::new(false));
        let result = spawn_command(
            &WardedConfig::default(),
            &StaticPolicy(Verdict::Ask {
                prompt: "operator approval".to_owned(),
            }),
            &RecordingSandbox(Arc::clone(&sandbox_called)),
            &RecordingEgress(Arc::clone(&egress_called)),
            &request(),
            successful_command(),
        );

        assert!(result.is_err());
        assert!(!sandbox_called.load(Ordering::SeqCst));
        assert!(!egress_called.load(Ordering::SeqCst));
    }

    #[test]
    fn allow_runs_through_sandbox_then_egress() {
        let sandbox_called = Arc::new(AtomicBool::new(false));
        let egress_called = Arc::new(AtomicBool::new(false));
        let mut child = spawn_command(
            &WardedConfig::default(),
            &StaticPolicy(Verdict::Allow),
            &RecordingSandbox(Arc::clone(&sandbox_called)),
            &RecordingEgress(Arc::clone(&egress_called)),
            &request(),
            successful_command(),
        )
        .expect("allowed command should spawn");

        let status = child.wait().expect("child should be waitable");
        assert!(status.success());
        assert!(sandbox_called.load(Ordering::SeqCst));
        assert!(egress_called.load(Ordering::SeqCst));
    }

    #[test]
    fn unwarded_mode_is_explicit_and_bypasses_containment() {
        let sandbox_called = Arc::new(AtomicBool::new(false));
        let egress_called = Arc::new(AtomicBool::new(false));
        let config = WardedConfig {
            execution_mode: ExecutionMode::Unwarded,
        };

        let mut child = spawn_command(
            &config,
            &StaticPolicy(Verdict::Deny {
                reason: "not consulted".to_owned(),
            }),
            &RecordingSandbox(Arc::clone(&sandbox_called)),
            &RecordingEgress(Arc::clone(&egress_called)),
            &request(),
            successful_command(),
        )
        .expect("explicit unwarded mode should plain-spawn");

        assert!(child.wait().expect("child should be waitable").success());
        assert!(!sandbox_called.load(Ordering::SeqCst));
        assert!(!egress_called.load(Ordering::SeqCst));
    }
}
