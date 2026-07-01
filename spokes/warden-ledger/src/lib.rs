//! warden-ledger — durable, append-only, HARNESS-AGNOSTIC policy/event ledger.
//! Every gated decision (Allow/Deny/Ask + egress + spend) lands here, tamper-evident
//! via a sha256 hash chain, with an OUT-OF-BAND checkpoint so an edit-and-recompute
//! is caught. SQLite is the durable store; the chain math is store-independent.
//!
//! PORT FROM:
//!   - cortex-governor  ledger.py:48-49,161-183   sha256 prev-hash chain + verify() that,
//!       against an external (head_hash,count) checkpoint, catches BOTH edit+recompute and
//!       tail-deletion — the two attacks a pure internal walk passes.
//!   - cortex-governor  ledger.py:70-96,144-159    GOVERNOR-owned decision ts (never the
//!       caller's claimed ts) + sidecar `<ledger>.checkpoint` written 0600 so a gate fails
//!       closed across processes (analysis2/cortex-governor.md §steal-worthy).
//!   - cyberware  infra/cwp/chainverify.py:55-84   verify_chain: genesis binds origin, exactly
//!       one genesis, seq mandatory+contiguous (a deleted/inserted record shows as a gap).
//!   - cyberware  infra/cwp/ledger.py:184-203      durable_append: ONE flock across
//!       {read tip -> compute prev+seq -> heal torn tail -> append -> fsync}; O(1) in depth,
//!       torn-tail recovery (analysis2/cyberware.md §steal-worthy: "a JSONL file IS the ledger").
//!   - coven  durable JSONL event ledger (canonical5 c3e0015) + hermes-plus-substrate receipt
//!       ledger — the "record every decision as an append-only event" shape this generalizes.
#![allow(dead_code, unused)]

use warden_core::{ActionRequest, Result, Verdict};

/// Monotonic per-ledger position. A gap in the scanned seq == a deleted/inserted record.
/// PORT: chainverify.py:61 — seq mandatory, integer, contiguous on every non-genesis record.
pub type Seq = u64;

pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// One append-only record. The ts is LEDGER-owned (trusted clock), never the caller's
/// claimed request ts — closes cortex-governor's "caller ts=0 evades the window" attack.
pub struct LedgerEvent {
    pub seq: Seq,
    pub decision_ts: u64,           // ledger-owned; the caller's claimed ts is audit-only
    pub request: ActionRequest,     // session · familiar · kind (harness-agnostic by construction)
    pub verdict: Verdict,           // Allow / Deny{reason} / Ask{prompt}
    pub prev_hash: String,          // links to the prior entry_hash
    pub entry_hash: String,         // sha256(canonical(fields) + prev_hash)
}

/// External anchor persisted OUT OF BAND (sidecar / second table). Head+count outside the
/// editable chain is what catches edit+recompute AND tail-deletion.
/// PORT: cortex-governor ledger.py:144-159 (_write_checkpoint / read_checkpoint).
pub struct Checkpoint {
    pub head_hash: String,
    pub count: u64,
}

/// (ok, first_bad_seq): `None` seq == a checkpoint mismatch the walk can't localize.
pub enum Integrity {
    Intact,
    Broken { at: Option<Seq> },
}

/// The one contract the chokepoint calls to record — and later to audit — every decision.
pub trait Ledger: Send + Sync {
    /// Append one event under a single critical section; returns its assigned Seq.
    fn append(&mut self, ev: LedgerEvent) -> Result<Seq>;
    /// Replay the chain after `after` (exclusive) — the read side for the dashboard/audit.
    fn scan(&self, after: Seq) -> Result<Vec<LedgerEvent>>;
    /// Walk + recompute every hash and linkage against the out-of-band checkpoint.
    fn verify(&self, cp: Option<&Checkpoint>) -> Result<Integrity>;
}

/// SQLite-backed hash-chained ledger. Durable store; chain math is store-independent.
pub struct SqliteLedger {
    // rusqlite conn · head cache · checkpoint sidecar handle ... (expand)
}

impl SqliteLedger {
    pub fn open(_path: &str) -> Result<Self> {
        todo!("open/create the events table + the out-of-band checkpoint row; recover a torn tail")
    }
}

impl Ledger for SqliteLedger {
    fn append(&mut self, _ev: LedgerEvent) -> Result<Seq> {
        // PORT: cyberware durable_append — ONE lock across read-tip -> prev+seq -> write -> fsync,
        // so N processes serialize into a single valid chain; then rewrite the checkpoint.
        todo!("compute prev=head_hash, entry_hash=sha256(canonical(fields)+prev), commit, checkpoint")
    }
    fn scan(&self, _after: Seq) -> Result<Vec<LedgerEvent>> {
        todo!("SELECT ... WHERE seq > after ORDER BY seq — the audit read side (coven event replay)")
    }
    fn verify(&self, _cp: Option<&Checkpoint>) -> Result<Integrity> {
        // PORT: cortex-governor verify()/chainverify verify_chain — recompute links, require
        // contiguous seq (gap => insert/delete), then anchor head+count to catch edit+recompute.
        todo!("walk chain; on any broken link/hash/seq-gap return Broken{{at}}; checkpoint mismatch => at=None")
    }
}

/// sha256(canonical(fields) + prev_hash). Canonical = sort-keys + tight separators (stable bytes).
/// PORT: cortex-governor ledger.py:43-49 (_canonical / _entry_hash).
pub fn entry_hash(_fields_canonical: &str, _prev_hash: &str) -> String {
    todo!("sha256 hex of canonical-fields concatenated with prev_hash")
}
