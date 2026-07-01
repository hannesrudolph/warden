//! warden-memory — trust-first agent memory.  DEEP ANCHOR #2.
//!
//! PORT FROM: FreeMark/resonant-lattice-memory  (the memory-cluster winner)
//!   - store_dream.py   cycle-driven decay/promote/prune (reinforce-on-use, exp decay,
//!                      dwell-gated tier promotion, prune-on-disuse) — a REAL dynamical system
//!   - attestation.py   TWO-CHANNEL anti-fabrication: fuzzy prose + EXACT specifics
//!                      (numbers/IDs by digit-core set membership) — the steal-worthy core
//!   - recall.py        authority marker [PRIORITY RULE] injection — A/B-proven 40% -> 100% obey
//!
//! SUBSTRATE: warden-ann (real HNSW). The corpus's memory "ANN" is an O(n) sqlite-vec scan;
//! swap the similarity step onto warden-ann (coder/hnsw ~1k LOC) — the open build nobody shipped
//! (see ../../analysis/coder-org-collection.md §hnsw).
#![allow(dead_code, unused)]

use warden_core::Result;

/// Forgetting is driven by a LOGICAL memory-cycle counter — NEVER wall-clock.
pub type MemoryCycle = u64;

pub struct Fact {
    pub id: u64,
    pub text: String,
    pub resonance: f64,        // up on reinforcement, down on decay; prune at <= 0
    pub tier: Tier,            // short -> mid -> long (long = decay-exempt)
    pub learned_at: MemoryCycle,
    pub pinned: bool,          // pinned => authority marker in the recall block
}

pub enum Tier { Short, Mid, Long, Superseded }

/// Result of the two-channel attestation verifier.
pub enum Attestation {
    Ok,
    SpecificMismatch, // a hard number/ID doesn't match the source -> DROP the fact
    ProseDrift,       // fuzzy prose channel disagrees -> flag
}

pub trait MemoryStore: Send + Sync {
    fn reinforce(&mut self, fact_id: u64) -> Result<()>;
    fn recall(&self, query: &str, k: usize) -> Result<Vec<Fact>>;
    /// The documented 12-step "dream cycle": decay -> promote -> prune -> resolve conflicts.
    fn dream_cycle(&mut self) -> Result<()>;
    /// Drop a fact whose hard numbers/IDs don't survive the exact channel.
    fn attest(&self, fact: &Fact, source: &str) -> Attestation;
}

/// Cycle-driven Hebbian store. PORT: resonant-lattice store_dream.py + store_facts.py.
pub struct ResonantLattice {
    cycle: MemoryCycle,
    // sqlite-vec today -> warden-ann tomorrow; FTS5; entity graph; HRR blobs ... (expand)
}

impl MemoryStore for ResonantLattice {
    fn reinforce(&mut self, _fact_id: u64) -> Result<()> {
        todo!("port store_facts.py:_reinforce_fact / reinforce_on_recall")
    }
    fn recall(&self, _query: &str, _k: usize) -> Result<Vec<Fact>> {
        todo!("hybrid vector(warden-ann)+FTS scoring, resonance tiebreak, pin-boost")
    }
    fn dream_cycle(&mut self) -> Result<()> {
        todo!("port store_dream.py: apply_cycle_decay -> promote_facts -> prune_weak_facts -> resolve_hrr_conflicts")
    }
    fn attest(&self, _fact: &Fact, _source: &str) -> Attestation {
        todo!("port attestation.py:_attest_source_quote — prose channel + exact specifics channel")
    }
}

/// The `[PRIORITY RULE]` marker injected into the recall block — the thing the model actually READS.
/// PORT: recall.py:_pinned_marker (mnemosyne computes a trust tier and never reads it; this is read).
pub fn authority_marker(fact: &Fact) -> Option<String> {
    if fact.pinned {
        todo!("emit `[PRIORITY RULE] {{..}}` prefix for pinned/high-authority facts")
    } else {
        None
    }
}
