//! warden-daemon — the substrate's heart: ONE spawn chokepoint.  ★
//!
//! THE non-negotiable shape (../../ARCHITECTURE.md; opencoven-bridge-plan.md's central insight):
//!   OpenCoven has ONE spawn site; omnigent re-implements containment across ~19 adapters.
//!   Every harness launch converges HERE, so policy + egress + sandbox attach ONCE.
//! PORT FROM: coven pty_runner.rs:307 `spawn_piped_with_observer`.
//!
//! RULE: if a change would create a SECOND spawn path, it's wrong.
#![allow(dead_code, unused)]

use warden_core::{ActionRequest, Verdict, WardedConfig};
use warden_policy::PolicyEngine;
use warden_egress::EgressJail;

fn main() {
    println!("warden — scaffold. The shape lives in ARCHITECTURE.md.");
    // wire: load WardedConfig -> build PolicyEngine (warden-policy),
    //       EgressJail (warden-egress), Sandbox (warden-sandbox), Memory (warden-memory).
}

/// THE chokepoint.
/// - warded_execution = false  -> plain spawn (coven's delegation-first stance, unchanged).
/// - warded_execution = true   -> policy gate, then spawn INSIDE egress + sandbox.
fn spawn_piped_with_observer(
    cfg: &WardedConfig,
    policy: &dyn PolicyEngine,
    egress: &dyn EgressJail,
    req: &ActionRequest,
) {
    if !cfg.warded_execution {
        // plain spawn — nothing attaches.
        todo!("plain PTY spawn (coven default path)");
    }

    match policy.evaluate(req) {
        Verdict::Allow => {
            // let mut cmd = build_command(req);
            // let cmd = sandbox.wrap(cmd);        // bwrap/seccomp/seatbelt
            // egress.spawn_jailed(&mut cmd)       // netns + DNAT — not an env proxy
            todo!("sandbox.wrap -> egress.spawn_jailed -> observe stream -> ledger + memory");
        }
        Verdict::Ask { prompt } => todo!("route to warden-policy ApprovalGate: {prompt}"),
        Verdict::Deny { reason } => { /* HALT, fail closed */ eprintln!("denied: {reason}"); }
    }
}
