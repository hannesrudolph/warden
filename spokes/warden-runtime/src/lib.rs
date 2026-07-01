//! warden-runtime — N execution-environment backends behind one interface.
//! Containment strategy #2: don't confine a process, GIVE the agent an env to run in.
//!
//! PORT FROM:
//!   - mux  src/node/runtime/Runtime.ts:357-629    the backend-agnostic `Runtime` interface
//!                                                  (exec :370 · createWorkspace :468 ·
//!                                                   postCreateSetup :524 · ensureReady :593)
//!   - mux  src/node/runtime/runtimeFactory.ts:141-232   the type→backend switch
//!                                                  (local/worktree/ssh/docker/devcontainer/coder)
//!   - coder/coder                                  Terraform-provisioned ephemeral VM/Pod workspaces
//!   - blink  packages/compute-protocol/src/schema.ts   3 swappable sandboxes (Docker/Coder/Daytona)
//! CORPUS VERDICT (../../analysis/coder-org-collection.md §4): worktrees DON'T isolate; containers
//!   and provisioned VM/Pods DO — coder/coder relocates isolation from process-sandbox up to infra.
#![allow(dead_code, unused)]

use warden_core::{HarnessId, Result, SessionId};
use std::collections::HashMap;
use std::process::Child;

/// Which execution backend materializes the environment. One variant per shipped provider.
/// PORT: runtimeFactory.ts:141 switch — Local/Worktree/Ssh/CoderWorkspace + blink's Daytona/Modal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    Local,          // no isolation — the project dir itself (LocalRuntime)
    Docker,         // container = the boundary (DockerRuntime)
    Devcontainer,   // host worktree + container exec (DevcontainerRuntime)
    Ssh,            // remote host over a transport (SSHRuntime)
    CoderWorkspace, // Terraform-provisioned ephemeral VM/Pod (CoderSSHRuntime + coderd)
    Daytona,        // blink swappable sandbox
    Modal,          // serverless container sandbox
}

/// The declarative ask: where to run, for whom, from what source. The hub gates THIS
/// (via warden-policy) before any backend provisions.
#[derive(Debug, Clone)]
pub struct RunSpec {
    pub session: SessionId,
    pub harness: HarnessId,
    pub backend: Backend,
    pub project_path: String,          // local git repo to seed the workspace from
    pub workspace_name: String,        // {srcBaseDir}/{project}/{workspace} — Runtime.ts:16-46
    pub env: HashMap<String, String>,  // MUX_ vars + forwarded secrets
}

/// A provisioned, ready-to-exec environment. Abstracts local vs remote vs container.
/// PORT: the `Runtime` object returned by createRuntime() (runtimeFactory.ts:126).
pub struct RunHandle {
    pub backend: Backend,
    pub workspace_path: String, // local path OR remote path, backend-defined (Runtime.ts:200)
    // ssh host · container id · coder workspace name · exec transport ... (expand)
}

/// The one interface every backend implements. Keep it minimal & low-level (Runtime.ts:8).
pub trait Runtime: Send + Sync {
    /// Provision (may be slow: pull image, `terraform apply`, wait-for-ready) then hand back
    /// a live environment. PORT: createWorkspace :468 + postCreateSetup :524 + ensureReady :593.
    fn spawn(&self, spec: &RunSpec) -> Result<RunHandle>;

    /// Stream a command inside a provisioned handle. PORT: Runtime.exec :370 (streaming I/O).
    fn exec(&self, _handle: &RunHandle, _command: &str) -> Result<Child> {
        todo!("stream stdin/stdout/stderr + exit code into the backend env")
    }

    /// Fail-closed readiness probe before routing a turn. PORT: ensureReady :593
    /// (Local=no-op, Docker=start-if-stopped, Coder=start workspace + poll until ready).
    fn ensure_ready(&self, _handle: &RunHandle) -> Result<()> {
        todo!("per-backend readiness; transient vs permanent — EnsureReadyResult :338")
    }
    // teardown() — deleteWorkspace :573 (worktree remove / rm -rf / coder delete); never auto-force.
}

/// The type→backend dispatch. PORT: createRuntime() switch (runtimeFactory.ts:126-232).
pub struct RuntimeFactory;

impl RuntimeFactory {
    pub fn create(_backend: &Backend) -> Result<Box<dyn Runtime>> {
        todo!("select LocalRuntime / DockerRuntime / CoderWorkspaceRuntime ... per Backend")
    }
}
