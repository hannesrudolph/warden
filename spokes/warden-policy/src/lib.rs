//! warden-policy — fail-closed tri-state policy engine.  DEEP ANCHOR #1 (governance).
//!
//! PORT FROM:
//!   - omnigent  runtime/policies/engine.py:230-358   layered ALLOW/DENY/ASK, fail-closed
//!   - omnigent  ApprovalCard                          unified per-tool ASK surface
//!
//! Corpus note: of omnigent's 10 governance items, the OpenCoven stack ships only 3 —
//! THIS engine is the single biggest gap (see ../../analysis/omnigent-vs-opencoven-10item.md).

use warden_core::{ActionRequest, Result, Verdict};

/// The one contract the chokepoint calls before any gated action.
/// Implementors MUST default to Deny on any uncertainty (fail closed).
pub trait PolicyEngine: Send + Sync {
    fn evaluate(&self, req: &ActionRequest) -> Verdict;
}

/// One layer of the policy (deny-list, spend-cap, host-allowlist, ...).
/// Returning `None` means the layer has no opinion.
pub trait PolicyLayer: Send + Sync {
    fn check(&self, req: &ActionRequest) -> Result<Option<Verdict>>;
}

/// Layered engine with order-independent severity:
/// `Deny` beats `Ask`, `Ask` beats `Allow`, and no decision defaults to `Deny`.
pub struct TriStatePolicy {
    layers: Vec<Box<dyn PolicyLayer>>,
}

impl TriStatePolicy {
    pub fn new() -> Self {
        Self { layers: Vec::new() }
    }

    pub fn with_layer(mut self, layer: Box<dyn PolicyLayer>) -> Self {
        self.layers.push(layer);
        self
    }
}

impl Default for TriStatePolicy {
    fn default() -> Self {
        Self::new()
    }
}

impl PolicyEngine for TriStatePolicy {
    fn evaluate(&self, req: &ActionRequest) -> Verdict {
        let mut saw_allow = false;
        let mut ask = None;

        for layer in &self.layers {
            match layer.check(req) {
                Err(error) => {
                    return Verdict::Deny {
                        reason: format!("policy layer failed closed: {error}"),
                    };
                }
                Ok(Some(Verdict::Deny { reason })) => return Verdict::Deny { reason },
                Ok(Some(Verdict::Ask { prompt })) if ask.is_none() => ask = Some(prompt),
                Ok(Some(Verdict::Ask { .. })) | Ok(None) => {}
                Ok(Some(Verdict::Allow)) => saw_allow = true,
            }
        }

        if let Some(prompt) = ask {
            Verdict::Ask { prompt }
        } else if saw_allow {
            Verdict::Allow
        } else {
            Verdict::Deny {
                reason: "no policy layer explicitly allowed the action".to_owned(),
            }
        }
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

#[cfg(test)]
mod tests {
    use super::{PolicyEngine, PolicyLayer, TriStatePolicy};
    use warden_core::{ActionKind, ActionRequest, FamiliarId, Result, SessionId, Verdict};

    struct StaticLayer(Option<Verdict>);

    impl PolicyLayer for StaticLayer {
        fn check(&self, _req: &ActionRequest) -> Result<Option<Verdict>> {
            Ok(self.0.clone())
        }
    }

    struct FailingLayer;

    impl PolicyLayer for FailingLayer {
        fn check(&self, _req: &ActionRequest) -> Result<Option<Verdict>> {
            Err(warden_core::Error::InvalidInput(
                "broken policy configuration".to_owned(),
            ))
        }
    }

    fn request() -> ActionRequest {
        ActionRequest {
            session: SessionId("session-1".to_owned()),
            familiar: FamiliarId("familiar-1".to_owned()),
            kind: ActionKind::Egress {
                host: "example.com".to_owned(),
            },
        }
    }

    #[test]
    fn empty_policy_denies() {
        assert!(matches!(
            TriStatePolicy::new().evaluate(&request()),
            Verdict::Deny { .. }
        ));
    }

    #[test]
    fn explicit_allow_proceeds() {
        let policy = TriStatePolicy::new().with_layer(Box::new(StaticLayer(Some(Verdict::Allow))));

        assert_eq!(policy.evaluate(&request()), Verdict::Allow);
    }

    #[test]
    fn ask_overrides_allow() {
        let policy = TriStatePolicy::new()
            .with_layer(Box::new(StaticLayer(Some(Verdict::Allow))))
            .with_layer(Box::new(StaticLayer(Some(Verdict::Ask {
                prompt: "approve?".to_owned(),
            }))));

        assert!(matches!(policy.evaluate(&request()), Verdict::Ask { .. }));
    }

    #[test]
    fn deny_overrides_allow_and_ask_regardless_of_order() {
        let policy = TriStatePolicy::new()
            .with_layer(Box::new(StaticLayer(Some(Verdict::Allow))))
            .with_layer(Box::new(StaticLayer(Some(Verdict::Ask {
                prompt: "approve?".to_owned(),
            }))))
            .with_layer(Box::new(StaticLayer(Some(Verdict::Deny {
                reason: "blocked".to_owned(),
            }))));

        assert_eq!(
            policy.evaluate(&request()),
            Verdict::Deny {
                reason: "blocked".to_owned(),
            }
        );
    }

    #[test]
    fn layer_errors_fail_closed() {
        let policy = TriStatePolicy::new()
            .with_layer(Box::new(StaticLayer(Some(Verdict::Allow))))
            .with_layer(Box::new(FailingLayer));

        assert!(matches!(policy.evaluate(&request()), Verdict::Deny { .. }));
    }
}
