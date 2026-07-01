//! warden-spend — deterministic spend gate.  The LLM emits only a score+reason;
//! CODE owns the money number.  Tier-2 containment, money edge.
//!
//! PORT FROM (PATTERN — all Python, ported to Rust): the money loop is decided by a
//! first-match rule registry, then executed through ONE door, then hash-chained.
//!   - arbiter/arbiter/policy/rules.py:30-38,346-362  first-match `_RULES` registry:
//!       ordered, most-dangerous-first; first non-None PolicyResult wins, else ESCALATE(safe).
//!   - arbiter/arbiter/policy/rules.py:66-99           payee allowlist = foundational fail-closed
//!       control (empty set approves nobody; unidentified vendor -> BLOCK).
//!   - arbiter/arbiter/policy/rules.py:102-139         duplicate-fingerprint + amount-mismatch BLOCK.
//!   - arbiter/arbiter/agent/agent.py:112-181          the SINGLE money door: `settle()` re-runs
//!       `decide()` and moves money ONLY on APPROVE; skipping the gate skips the only door.
//!   - cyberware/infra/settle/money.py:25-37,45-98     exact-decimal `Money` (scale-4 HALF_EVEN),
//!       binary float REFUSED at the type boundary (the AST float-ban lint proves it, :123).
//!   - cyberware/infra/settle/engine.py:30-33,69-70    settle-AT-MOST-ONCE keyed on the signed
//!       `quote_sha`, NEVER the attacker-chosen run_id (spent-quote guard = replay-proof).
//!   - pio/lib/premium-pricing.ts:64-72                clamp-the-model: LLM emits score in [0,1];
//!       code clamps into a fixed band — the model influences but cannot set the number.
//! CORPUS VERDICT (../../analysis2/{arbiter,cyberware,pio}.md): rules decide first, the LLM is
//!   bounded to a score; a raw model never names the amount and never holds the rail.
#![allow(dead_code, unused)]

use warden_core::{FamiliarId, Result, SessionId, Verdict};

/// Exact money in minor units (cents). NEVER a float — a binary float would
/// re-introduce representation error into a balance (cyberware money.py float-ban).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cents(pub i64);

/// What the CODE evaluates. The LLM contributes ONLY `score`/`reason`; every field
/// that names or bounds the money (`amount`, `payee`, `quote_sha`) is code-owned.
#[derive(Debug, Clone)]
pub struct SpendRequest {
    pub session: SessionId,
    pub familiar: FamiliarId,
    pub payee: String,
    pub amount: Cents,
    /// Signed request identity — settlement is idempotent on THIS, never a caller id.
    pub quote_sha: String,
    /// Duplicate detection key (payee, amount, ref).
    pub fingerprint: String,
    /// The one thing the model gets to say — clamped into [0,1], advisory only.
    pub llm_score: f32,
}

/// A first-match rule: returns `Some(Verdict)` to decide, `None` to defer.
/// PORT FROM arbiter/policy/rules.py:27 (`RuleFn`) — a pure fn over req + budget.
pub type SpendRule = fn(&SpendRequest, &SpendBudget) -> Option<Verdict>;

/// Code-owned money envelope. `reserve_floor` is the balance that must survive.
#[derive(Debug, Clone)]
pub struct SpendBudget {
    pub remaining: Cents,
    pub reserve_floor: Cents,
    pub allowed_payees: Vec<String>,   // empty = approve nobody (fail closed)
    pub seen_fingerprints: Vec<String>,
}

/// One tamper-evident receipt, hash-chained to its predecessor (cyberware DSSE lineage).
#[derive(Debug, Clone)]
pub struct Receipt {
    pub quote_sha: String,
    pub amount: Cents,
    pub prev_hash: String,
    pub this_hash: String,
}

/// The gate. `authorize` is pure judgment; a real settle-door lives at the daemon/hub
/// (cross-spoke: warden-ledger records the chain, warden-daemon holds the rail).
pub trait SpendGate: Send + Sync {
    /// Run the first-match registry; first rule to fire wins, else fail-closed Ask/Deny.
    /// PORT FROM arbiter/policy/rules.py:346-362 (`evaluate`) — no match => ESCALATE(safe).
    fn authorize(&self, req: &SpendRequest) -> Verdict;
}

/// First-match registry over the money rules (payee-allowlist, duplicate, amount-mismatch,
/// over-budget, reserve-floor), plus the single "money door" and the receipt chain.
pub struct DeterministicGate {
    rules: Vec<SpendRule>,   // ordered, most-dangerous-first
    budget: SpendBudget,
    chain_tip: String,       // last receipt hash — the spent-quote guard hangs off this
}

impl SpendGate for DeterministicGate {
    fn authorize(&self, _req: &SpendRequest) -> Verdict {
        todo!("run rules first-match (payee/dup/mismatch/over-budget/reserve); else Deny — fail closed")
    }
}

impl DeterministicGate {
    /// The SINGLE money door. Re-runs `authorize`; moves money ONLY on `Verdict::Allow`,
    /// idempotent on `quote_sha`, and appends one hash-chained receipt.
    /// PORT FROM arbiter/agent/agent.py:112-181 + cyberware/engine.py:69-70 (settle-at-most-once).
    pub fn settle(&mut self, _req: &SpendRequest) -> Result<Receipt> {
        todo!("Allow-only; refuse if quote_sha already in chain; append prev_hash->this_hash receipt")
    }

    /// Clamp the model's contribution into [0,1] — code, not the LLM, owns the band.
    /// PORT FROM pio/lib/premium-pricing.ts:64-67 (`clampScore`).
    fn clamp_score(_score: f32) -> f32 {
        todo!("Number.isFinite guard -> 0; then min(1, max(0, score))")
    }
}
