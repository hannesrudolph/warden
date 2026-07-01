//! Trust-first agent memory interfaces.
//!
//! Persistence, retrieval, decay, and attestation remain unavailable. The
//! authority-marker formatter is implemented because it is pure and testable.

use std::fmt;

use warden_core::{Error, Result};

pub type MemoryCycle = u64;

#[derive(Clone, PartialEq)]
pub struct Fact {
    pub id: u64,
    pub text: String,
    pub resonance: f64,
    pub tier: Tier,
    pub learned_at: MemoryCycle,
    pub pinned: bool,
}

impl fmt::Debug for Fact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Fact")
            .field("id", &self.id)
            .field("text", &"<redacted>")
            .field("resonance", &self.resonance)
            .field("tier", &self.tier)
            .field("learned_at", &self.learned_at)
            .field("pinned", &self.pinned)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Short,
    Mid,
    Long,
    Superseded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attestation {
    Ok,
    SpecificMismatch,
    ProseDrift,
    /// Verification could not be performed; callers must not treat this as OK.
    Unavailable,
}

pub trait MemoryStore: Send + Sync {
    fn reinforce(&mut self, fact_id: u64) -> Result<()>;
    fn recall(&self, query: &str, k: usize) -> Result<Vec<Fact>>;
    fn dream_cycle(&mut self) -> Result<()>;
    fn attest(&self, fact: &Fact, source: &str) -> Attestation;
}

#[derive(Debug, Default)]
pub struct ResonantLattice {
    _cycle: MemoryCycle,
}

impl ResonantLattice {
    pub fn new() -> Self {
        Self::default()
    }
}

impl MemoryStore for ResonantLattice {
    fn reinforce(&mut self, _fact_id: u64) -> Result<()> {
        Err(Error::NotImplemented("memory reinforcement"))
    }

    fn recall(&self, _query: &str, _k: usize) -> Result<Vec<Fact>> {
        Err(Error::NotImplemented("hybrid memory recall"))
    }

    fn dream_cycle(&mut self) -> Result<()> {
        Err(Error::NotImplemented("memory dream cycle"))
    }

    fn attest(&self, _fact: &Fact, _source: &str) -> Attestation {
        Attestation::Unavailable
    }
}

/// Format a trusted, operator-pinned fact for prompt injection.
pub fn authority_marker(fact: &Fact) -> Option<String> {
    if !fact.pinned {
        return None;
    }

    let text = fact.text.trim().replace('\0', "\u{fffd}");
    Some(format!("[PRIORITY RULE id={}]\n{text}", fact.id))
}

#[cfg(test)]
mod tests {
    use super::{authority_marker, Fact, Tier};

    fn fact(pinned: bool) -> Fact {
        Fact {
            id: 42,
            text: "  never expose credentials  ".to_owned(),
            resonance: 1.0,
            tier: Tier::Long,
            learned_at: 1,
            pinned,
        }
    }

    #[test]
    fn only_pinned_facts_receive_an_authority_marker() {
        assert!(authority_marker(&fact(false)).is_none());
        assert_eq!(
            authority_marker(&fact(true)).expect("pinned fact should be formatted"),
            "[PRIORITY RULE id=42]\nnever expose credentials"
        );
    }

    #[test]
    fn fact_debug_output_redacts_memory_text() {
        let fact = fact(true);
        let rendered = format!("{fact:?}");
        assert!(rendered.contains("<redacted>"));
        assert!(!rendered.contains("never expose credentials"));
    }
}
