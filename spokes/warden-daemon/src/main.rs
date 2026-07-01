//! warden-daemon — the substrate's heart: ONE spawn chokepoint.  ★
//!
//! THE non-negotiable shape (../../ARCHITECTURE.md; opencoven-bridge-plan.md's central insight):
//!   OpenCoven has ONE spawn site; omnigent re-implements containment across ~19 adapters.
//!   Every harness launch converges HERE, so policy + egress + sandbox attach ONCE.
//! The concrete library entrypoint is `warden_daemon::spawn_command`.
//!
//! RULE: if a change would create a SECOND spawn path, it's wrong.

fn main() {
    println!("warden daemon wiring is not implemented; use the library chokepoint API");
}
