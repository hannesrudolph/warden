//! warden-sandbox — OS process sandbox that CONFINES a harness process.  Tier-2 containment.
//!
//! PORT FROM: omnigent (Python→Rust) + coder/portabledesktop (Go→Rust supervision)
//!   - inner/bwrap_sandbox.py:335-470   bwrap argv build: ro-bind /usr,/lib,/bin; --proc/--dev/
//!                                       --tmpfs; cwd RO-by-default; $HOME never mounted;
//!                                       --unshare-net/pid/uts/ipc + --die-with-parent
//!   - inner/bwrap_sandbox.py:472-631   activate(): PR_SET_NO_NEW_PRIVS + seccomp baseline +
//!                                       clone(CLONE_NEW* -> EPERM) / clone3 -> ENOSYS /
//!                                       socket() family allowlist (AF_UNIX/INET/INET6)
//!   - inner/seatbelt_sandbox.py:4,309-370   macOS: `sandbox-exec -f <0600 SBPL>` (deny default;
//!                                       -f not -p so the profile isn't leaked via `ps aux`)
//!   - portabledesktop pd/internal/desktop/desktop.go:382-413  waitForPort exp-backoff+jitter
//!   - portabledesktop pd/internal/desktop/desktop.go:418-449  killPid SIGTERM->poll->SIGKILL
//!
//! CORPUS VERDICT (../../analysis/coder-org-collection.md §3c, ../../analysis/omnigent.md):
//! omnigent CONFINES but gives no GUI; portabledesktop PROVISIONS a GUI with ZERO isolation.
//! The wrap MUST fail LOUD when the backend binary is missing — never a silent unsandboxed run.
//! This spoke COMPOSES with warden-egress: wrap inside `--unshare-net`, relay->proxy = only route.
#![allow(dead_code, unused)]

use warden_core::{Result, Verdict};
use std::process::Command;
use std::time::Duration;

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

/// Linux: `bwrap` mount/pid/uts/ipc/net unshare + a hardened seccomp BPF applied
/// AFTER PR_SET_NO_NEW_PRIVS inside the helper. `$HOME` never mounted; cwd RO by default.
/// PORT: bwrap_sandbox.py wrap_launcher_argv (:335) + activate (:472).
pub struct BwrapSandbox {
    // ro_dirs · etc_binds · write_roots · unshare_net · seccomp rules ... (expand)
}

impl Sandbox for BwrapSandbox {
    fn wrap(&self, _cmd: Command) -> Result<Command> {
        // MUST fail loud (Err) if `bwrap` is not on PATH — no silent fallback.
        todo!("build bwrap argv (ro-binds, --proc/--dev/--tmpfs, cwd RO, --unshare-net/pid/uts/ipc, --die-with-parent) + defer seccomp to a re-exec activate()")
    }
}

/// macOS: prepend `sandbox-exec -f <0600 SBPL tempfile>`; `(deny default)` baseline,
/// no mach-priv-host-port / iokit-open. `-f` (file) not `-p` so `ps aux` can't read the profile.
/// PORT: seatbelt_sandbox.py (:4, :309-370).
pub struct SeatbeltSandbox {
    // sbpl_profile_path · max_profile_bytes · allow_network ... (expand)
}

impl Sandbox for SeatbeltSandbox {
    fn wrap(&self, _cmd: Command) -> Result<Command> {
        todo!("write 0600 SBPL profile (deny default + narrow cwd/scratch allows) then prepend `sandbox-exec -f <path>`")
    }
}

/// Default local supervisor. PORT: portabledesktop desktop.go:382/418.
pub struct LocalSupervisor;

impl Supervisor for LocalSupervisor {
    fn wait_for_port(&self, _host: &str, _port: u16, _timeout: Duration) -> Result<()> {
        todo!("port waitForPort: DialTimeout loop, backoff=min(500ms, 50ms*2^n)+rand(0..30)ms, cap at remaining")
    }
    fn stop(&self, _pid: u32, _grace: Duration) -> Result<()> {
        todo!("port killPid: SIGTERM -> poll signal(0) every 100ms until grace -> SIGKILL")
    }
}
