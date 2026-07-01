//! Outbound-network policy and jail interfaces.
//!
//! The strong Linux netns/nftables implementation is unavailable. The weak
//! environment-proxy type intentionally does not implement `EgressJail`.

use std::process::{Child, Command};
use warden_core::{Error, Result, Verdict};

/// Evaluate a single outbound request against the allowlist (default Deny).
pub trait EgressRules: Send + Sync {
    fn evaluate_host(&self, host: &str) -> Verdict;
}

/// Spawn a child with ALL egress forced through the jail.
pub trait EgressJail: Send + Sync {
    fn spawn_jailed(&self, cmd: &mut Command) -> Result<Child>;
}

/// Placeholder for a strong Linux netns/nftables/DNS jail.
#[derive(Debug, Default)]
pub struct NetnsJail;

impl EgressJail for NetnsJail {
    fn spawn_jailed(&self, _cmd: &mut Command) -> Result<Child> {
        Err(Error::NotImplemented(
            "Linux netns and nftables egress jail",
        ))
    }
}

/// WEAK tier — env-var proxy only. The escapable honor system; macOS fallback.
/// Named explicitly so nobody mistakes it for real containment.
pub struct WeakEnvProxyJail {
    pub proxy_url: String,
}
