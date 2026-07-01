//! warden-egress — per-process outbound network jail.  Tier-2 containment.
//!
//! PORT FROM: coder/httpjail  (ALREADY RUST — the lightest translation in the workspace)
//!   - src/jail/linux/mod.rs:24-60,322-347   netns + nftables DNAT: captures ALL traffic,
//!                                            even children that ignore http_proxy env
//!   - src/jail/linux/dns.rs:11               dummy-DNS -> 6.6.6.6 + /etc/netns resolv (kills DNS exfil)
//!   - src/jail/managed.rs                    canary-heartbeat orphan reaper
//! Layer on top (omnigent rules.py:49-65): host-safe regex + declarative allowlist DSL.
//!
//! CORPUS VERDICT (../../analysis/coder-org-collection.md §3a): an env-var proxy is the WEAK
//! tier — a raw-socket / env-stripping child escapes it. That is bridge-plan step 1.2 today
//! AND omnigent's own egress. Strong egress MUST fuse with the sandbox (run inside `--unshare-net`).
#![allow(dead_code, unused)]

use warden_core::{Result, Verdict};
use std::process::{Child, Command};

/// Evaluate a single outbound request against the allowlist (default Deny).
pub trait EgressRules: Send + Sync {
    fn evaluate_host(&self, host: &str) -> Verdict;
}

/// Spawn a child with ALL egress forced through the jail.
pub trait EgressJail: Send + Sync {
    fn spawn_jailed(&self, cmd: &mut Command) -> Result<Child>;
}

/// STRONG tier — Linux netns + nftables DNAT + sentinel DNS.
/// PORT: httpjail src/jail/linux/mod.rs + dns.rs + managed.rs.
pub struct NetnsJail {
    // veth pair · nft handle · dns override · orphan reaper ... (expand)
}

impl EgressJail for NetnsJail {
    fn spawn_jailed(&self, _cmd: &mut Command) -> Result<Child> {
        todo!("port httpjail netns + nftables DNAT + /etc/netns resolv override")
    }
}

/// WEAK tier — env-var proxy only. The escapable honor system; macOS fallback.
/// Named explicitly so nobody mistakes it for real containment.
pub struct WeakEnvProxyJail {
    pub proxy_url: String,
}
