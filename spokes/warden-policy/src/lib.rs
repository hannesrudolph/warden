//! warden-policy — fail-closed tri-state policy engine.  DEEP ANCHOR #1 (governance).
//!
//! PORT FROM:
//!   - omnigent  runtime/policies/engine.py:230-358   layered ALLOW/DENY/ASK, fail-closed
//!   - omnigent  ApprovalCard                          unified per-tool ASK surface
//!
//! Corpus note: of omnigent's 10 governance items, the OpenCoven stack ships only 3 —
//! THIS engine is the single biggest gap (see ../../analysis/omnigent-vs-opencoven-10item.md).
#![allow(dead_code, unused)]

use warden_core::{ActionRequest, Result, Verdict};

/// The one contract the chokepoint calls before any gated action.
/// Implementors MUST default to Deny on any uncertainty (fail closed).
pub trait PolicyEngine: Send + Sync {
    fn evaluate(&self, req: &ActionRequest) -> Verdict;
}

/// One layer of the policy (deny-list, spend-cap, host-allowlist, ...).
/// First layer to return a non-`None` verdict wins.
pub trait PolicyLayer: Send + Sync {
    fn check(&self, req: &ActionRequest) -> Option<Verdict>;
}

/// Layered engine: hard-deny before escalate; no layer matches => Deny.
pub struct TriStatePolicy {
    layers: Vec<Box<dyn PolicyLayer>>,
}

impl TriStatePolicy {
    pub fn new() -> Self { Self { layers: Vec::new() } }
    pub fn with_layer(mut self, layer: Box<dyn PolicyLayer>) -> Self {
        self.layers.push(layer);
        self
    }
}

impl PolicyEngine for TriStatePolicy {
    fn evaluate(&self, _req: &ActionRequest) -> Verdict {
        // PORT: omnigent engine.py:230-358 — walk layers, hard-deny beats escalate,
        // default Deny. NEVER return Allow on an error path.
        todo!("layered fail-closed evaluation")
    }
}

/// A human-facing prompt for an `Ask` verdict — the unified approval card.
pub struct ApprovalCard {
    pub prompt: String,
    pub request_summary: String,
    // risk · diff · single-use grant token ... (expand)
}

/// Where an `Ask` goes to be answered (CLI, cockpit, messaging).
pub trait ApprovalGate: Send + Sync {
    fn ask(&self, card: ApprovalCard) -> Result<bool>;
}
