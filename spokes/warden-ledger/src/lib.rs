//! Ledger contracts and a domain-separated hash-chain primitive.
//!
//! SQLite storage, atomic append, verification, and external checkpoints are
//! unavailable. The crate does not currently provide durable audit records.

use sha2::{Digest, Sha256};
use warden_core::{ActionRequest, Error, Result, Verdict};

/// Monotonic per-ledger position. A gap in the scanned seq == a deleted/inserted record.
/// PORT: chainverify.py:61 — seq mandatory, integer, contiguous on every non-genesis record.
pub type Seq = u64;

pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// One append-only record. The ts is LEDGER-owned (trusted clock), never the caller's
/// claimed request ts — closes cortex-governor's "caller ts=0 evades the window" attack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEvent {
    pub seq: Seq,
    pub decision_ts: u64,
    pub request: ActionRequest,
    pub verdict: Verdict,
    pub prev_hash: String,
    pub entry_hash: String,
}

/// Caller-owned data accepted by `Ledger::append`.
///
/// Sequence, timestamp, linkage, and hash are intentionally absent so callers
/// cannot forge ledger-owned metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewLedgerEvent {
    pub request: ActionRequest,
    pub verdict: Verdict,
}

/// External anchor persisted in a separate trust/storage boundary.
///
/// A second table in the same database is not out of band and is insufficient
/// to detect an attacker who can rewrite the database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkpoint {
    pub head_hash: String,
    pub count: u64,
}

/// (ok, first_bad_seq): `None` seq == a checkpoint mismatch the walk can't localize.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Integrity {
    Intact,
    Broken { at: Option<Seq> },
}

/// The one contract the chokepoint calls to record — and later to audit — every decision.
pub trait Ledger: Send + Sync {
    /// Append one event under a single critical section; returns the completed record.
    fn append(&mut self, event: NewLedgerEvent) -> Result<LedgerEvent>;
    /// Replay the chain after `after` (exclusive) — the read side for the dashboard/audit.
    fn scan(&self, after: Seq) -> Result<Vec<LedgerEvent>>;
    /// Walk + recompute every hash and linkage against the out-of-band checkpoint.
    fn verify(&self, cp: Option<&Checkpoint>) -> Result<Integrity>;
}

/// Placeholder for a SQLite-backed hash-chained ledger.
pub struct SqliteLedger;

impl SqliteLedger {
    pub fn open(_path: &str) -> Result<Self> {
        Err(Error::NotImplemented(
            "SQLite ledger storage and checkpoint recovery are not implemented",
        ))
    }
}

impl Ledger for SqliteLedger {
    fn append(&mut self, _event: NewLedgerEvent) -> Result<LedgerEvent> {
        Err(Error::NotImplemented(
            "atomic SQLite ledger append is not implemented",
        ))
    }

    fn scan(&self, _after: Seq) -> Result<Vec<LedgerEvent>> {
        Err(Error::NotImplemented(
            "SQLite ledger replay is not implemented",
        ))
    }

    fn verify(&self, _cp: Option<&Checkpoint>) -> Result<Integrity> {
        Err(Error::NotImplemented(
            "SQLite ledger verification is not implemented",
        ))
    }
}

/// Hash a canonical event payload with an unambiguous, domain-separated chain link.
pub fn entry_hash(fields_canonical: &[u8], prev_hash: &str) -> Result<String> {
    if prev_hash.len() != 64
        || !prev_hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(Error::InvalidInput(
            "previous hash must be 64 lowercase hex characters".to_owned(),
        ));
    }

    let mut hasher = Sha256::new();
    hasher.update(b"warden-ledger-v1\0");
    hasher.update((prev_hash.len() as u64).to_be_bytes());
    hasher.update(prev_hash.as_bytes());
    hasher.update((fields_canonical.len() as u64).to_be_bytes());
    hasher.update(fields_canonical);
    Ok(hex_lower(&hasher.finalize()))
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{entry_hash, GENESIS};

    #[test]
    fn entry_hash_is_stable_and_domain_separated() {
        let first = entry_hash(br#"{"a":1}"#, GENESIS).expect("valid hash input");
        let second = entry_hash(br#"{"a":1}"#, GENESIS).expect("valid hash input");
        let different = entry_hash(br#"{"a":1} "#, GENESIS).expect("valid hash input");

        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
        assert_ne!(first, different);
    }

    #[test]
    fn entry_hash_rejects_malformed_chain_links() {
        assert!(entry_hash(b"{}", "not-a-hash").is_err());
        assert!(entry_hash(b"{}", &"A".repeat(64)).is_err());
    }
}
