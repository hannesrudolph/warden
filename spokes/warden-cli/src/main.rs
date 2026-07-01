//! warden-cli — the operator CLI (`wardenctl`).  The human seam onto the daemon.
//!
//! PORT FROM: coven crates/coven-cli  (ALREADY RUST — port the SHAPE, not clap)
//!   - src/main.rs:68-244    the `Command` subcommand enum (Doctor · Sessions · Adapter ...)
//!   - src/main.rs:377-476   `run_cli` — the one `match cli.command` dispatch table
//!   - src/main.rs:415-427   Sessions {list,json} -> tui::sessions::run_command
//!   - src/main.rs:452       Attach { session_id } -> attach_session (session attach seam)
//!   - src/main.rs:714-782   run_doctor — store · daemon · harness · familiars readiness sweep
//!   - src/main.rs:828-861   adapter list -> spoke/adapter roster (rename adapter->spoke here)
//! ANALYSIS: ../../analysis/coven-cave.md — the daemon is the brain; the CLI/GUI only PROXY it.
//!
//! Divergence from coven: NO clap (std-only arg parse), and this CLI is warded —
//! `policy test` dry-runs an ActionRequest through the daemon's PolicyEngine so an
//! operator can see ALLOW/DENY/ASK before a real spawn.  Never executes; it asks.
#![allow(dead_code, unused)]

use warden_core::{ActionRequest, HarnessId, Result, SessionId, Verdict, WardedConfig};

/// Parsed operator invocation — the `wardenctl <verb> <noun>` sketch.
/// Every arm is a daemon RPC or a local readiness probe; none spawn directly.
enum Cmd {
    Session(SessionVerb),
    Policy(PolicyVerb),
    Spoke(SpokeVerb),
    Doctor,
}

enum SessionVerb {
    List,
    Attach(SessionId), // -> daemon replay/follow seam (coven main.rs:452)
}

enum PolicyVerb {
    Show,           // dump the active fail-closed layer stack + WardedConfig
    Test(String),   // dry-run one ActionRequest -> Verdict; ALLOW/DENY/ASK, no spawn
}

enum SpokeVerb {
    List, // roster of loaded spokes + readiness (coven `adapter list`, main.rs:836)
}

fn main() {
    // std-only parse (coven uses clap; a spoke stays external-crate-free).
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match parse(&argv).and_then(dispatch) {
        Ok(()) => {}
        Err(e) => {
            eprintln!("wardenctl: {e:?}");
            std::process::exit(1);
        }
    }
}

/// Hand-rolled arg parse over `std::env::args` — no clap in a spoke.
fn parse(_argv: &[String]) -> Result<Cmd> {
    todo!("port coven Cli::parse shape: verb+noun -> Cmd; --help/usage on empty or bad args")
}

/// The single dispatch table — mirrors coven `run_cli`'s `match cli.command`.
fn dispatch(cmd: Cmd) -> Result<()> {
    match cmd {
        Cmd::Session(SessionVerb::List) => todo!("RPC daemon session ledger -> table/json"),
        Cmd::Session(SessionVerb::Attach(_s)) => todo!("attach: replay + follow live session"),
        Cmd::Policy(PolicyVerb::Show) => todo!("print active PolicyEngine layers + WardedConfig"),
        Cmd::Policy(PolicyVerb::Test(_a)) => todo!("dry-run ActionRequest -> Verdict, print card"),
        Cmd::Spoke(SpokeVerb::List) => todo!("query daemon for loaded spokes + readiness marks"),
        Cmd::Doctor => todo!("port run_doctor: socket · policy · egress · memory readiness sweep"),
    }
}
