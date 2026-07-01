//! Deterministic in-memory spend authorization primitives.
//!
//! The model may provide an advisory score, but code owns the amount, payee,
//! budget checks, replay protection, and receipt hash chain. No payment rail is
//! implemented in this crate.

use std::collections::HashSet;

use sha2::{Digest, Sha256};
use warden_core::{Error, FamiliarId, Result, SessionId, Verdict};

/// Exact, non-negative money in minor units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cents(i64);

impl Cents {
    pub fn new(value: i64) -> Result<Self> {
        if value < 0 {
            return Err(Error::InvalidInput(
                "money amount must not be negative".to_owned(),
            ));
        }
        Ok(Self(value))
    }

    pub const fn zero() -> Self {
        Self(0)
    }

    pub const fn get(self) -> i64 {
        self.0
    }

    fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).and_then(
            |value| {
                if value < 0 {
                    None
                } else {
                    Some(Self(value))
                }
            },
        )
    }
}

/// Code-owned request data. `llm_score` is advisory and cannot bypass rules.
#[derive(Debug, Clone)]
pub struct SpendRequest {
    pub session: SessionId,
    pub familiar: FamiliarId,
    pub payee: String,
    pub currency: String,
    pub amount: Cents,
    /// Opaque signed request digest. Authenticity must be verified upstream.
    pub quote_sha: String,
    /// Code-owned invoice/order/reference identifier used for duplicate detection.
    pub reference: String,
    pub llm_score: f32,
}

/// A custom rule runs only after built-in structural, allowlist, replay, and
/// budget checks pass. First returned verdict wins.
pub type SpendRule = fn(&SpendRequest, &SpendBudget) -> Option<Verdict>;

#[derive(Debug, Clone)]
pub struct SpendBudget {
    currency: String,
    remaining: Cents,
    reserve_floor: Cents,
    allowed_payees: HashSet<String>,
    seen_fingerprints: HashSet<String>,
}

impl SpendBudget {
    pub fn new(
        currency: String,
        remaining: Cents,
        reserve_floor: Cents,
        allowed_payees: impl IntoIterator<Item = String>,
    ) -> Result<Self> {
        validate_currency(&currency)?;
        if reserve_floor > remaining {
            return Err(Error::InvalidInput(
                "reserve floor must not exceed remaining budget".to_owned(),
            ));
        }

        let allowed_payees: HashSet<_> = allowed_payees
            .into_iter()
            .filter(|payee| !payee.trim().is_empty())
            .collect();
        Ok(Self {
            currency,
            remaining,
            reserve_floor,
            allowed_payees,
            seen_fingerprints: HashSet::new(),
        })
    }

    pub const fn remaining(&self) -> Cents {
        self.remaining
    }

    pub fn currency(&self) -> &str {
        &self.currency
    }

    pub const fn reserve_floor(&self) -> Cents {
        self.reserve_floor
    }
}

/// One in-memory authorization receipt. Durable recording belongs in
/// `warden-ledger` once that backend exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub quote_sha: String,
    pub currency: String,
    pub amount: Cents,
    pub prev_hash: String,
    pub this_hash: String,
}

pub trait SpendGate: Send + Sync {
    fn authorize(&self, request: &SpendRequest) -> Verdict;
}

pub struct DeterministicGate {
    rules: Vec<SpendRule>,
    budget: SpendBudget,
    chain_tip: String,
    settled_quotes: HashSet<String>,
}

impl DeterministicGate {
    pub fn new(budget: SpendBudget) -> Self {
        Self {
            rules: Vec::new(),
            budget,
            chain_tip: "0".repeat(64),
            settled_quotes: HashSet::new(),
        }
    }

    pub fn with_rule(mut self, rule: SpendRule) -> Self {
        self.rules.push(rule);
        self
    }

    pub const fn budget(&self) -> &SpendBudget {
        &self.budget
    }

    /// Authorize and record a debit in memory. This method does not call an
    /// external payment provider.
    pub fn settle(&mut self, request: &SpendRequest) -> Result<Receipt> {
        match self.authorize(request) {
            Verdict::Allow => {}
            Verdict::Deny { reason } => return Err(Error::Denied(reason)),
            Verdict::Ask { prompt } => {
                return Err(Error::Denied(format!(
                    "approval required before settlement: {prompt}"
                )));
            }
        }

        let remaining = self
            .budget
            .remaining
            .checked_sub(request.amount)
            .ok_or_else(|| Error::Denied("spend exceeds remaining budget".to_owned()))?;
        let receipt = Receipt {
            quote_sha: request.quote_sha.clone(),
            currency: request.currency.clone(),
            amount: request.amount,
            prev_hash: self.chain_tip.clone(),
            this_hash: receipt_hash(&self.chain_tip, request),
        };

        self.budget.remaining = remaining;
        self.budget
            .seen_fingerprints
            .insert(request_fingerprint(request));
        self.settled_quotes.insert(request.quote_sha.clone());
        self.chain_tip.clone_from(&receipt.this_hash);
        Ok(receipt)
    }

    /// Clamp a model-provided score into `[0, 1]`. Non-finite values become 0.
    pub fn clamp_score(score: f32) -> f32 {
        if score.is_finite() {
            score.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    fn built_in_verdict(&self, request: &SpendRequest) -> Option<Verdict> {
        if request.payee.trim().is_empty()
            || request.payee.len() > 512
            || request.reference.trim().is_empty()
            || request.reference.len() > 1024
            || !is_lower_hex_sha256(&request.quote_sha)
        {
            return Some(Verdict::Deny {
                reason: "spend request has invalid payee, reference, or quote hash".to_owned(),
            });
        }
        if request.amount == Cents::zero() {
            return Some(Verdict::Deny {
                reason: "zero-value spends are not permitted".to_owned(),
            });
        }
        if request.currency != self.budget.currency {
            return Some(Verdict::Deny {
                reason: "spend currency does not match the budget currency".to_owned(),
            });
        }
        if !self.budget.allowed_payees.contains(&request.payee) {
            return Some(Verdict::Deny {
                reason: "payee is not allowlisted".to_owned(),
            });
        }
        if self
            .budget
            .seen_fingerprints
            .contains(&request_fingerprint(request))
        {
            return Some(Verdict::Deny {
                reason: "duplicate spend fingerprint".to_owned(),
            });
        }
        if self.settled_quotes.contains(&request.quote_sha) {
            return Some(Verdict::Deny {
                reason: "quote has already been settled".to_owned(),
            });
        }

        match self.budget.remaining.checked_sub(request.amount) {
            Some(remaining) if remaining >= self.budget.reserve_floor => None,
            _ => Some(Verdict::Deny {
                reason: "spend would exceed the budget or reserve floor".to_owned(),
            }),
        }
    }
}

impl SpendGate for DeterministicGate {
    fn authorize(&self, request: &SpendRequest) -> Verdict {
        if let Some(verdict) = self.built_in_verdict(request) {
            return verdict;
        }

        for rule in &self.rules {
            if let Some(verdict) = rule(request, &self.budget) {
                return verdict;
            }
        }

        Verdict::Deny {
            reason: "no spend rule explicitly allowed the request".to_owned(),
        }
    }
}

fn is_lower_hex_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn validate_currency(currency: &str) -> Result<()> {
    if currency.len() != 3 || !currency.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err(Error::InvalidInput(
            "currency must be a three-letter uppercase code".to_owned(),
        ));
    }
    Ok(())
}

fn request_fingerprint(request: &SpendRequest) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"warden-spend-fingerprint-v1\0");
    hash_field(&mut hasher, request.payee.as_bytes());
    hash_field(&mut hasher, request.currency.as_bytes());
    hasher.update(request.amount.get().to_be_bytes());
    hash_field(&mut hasher, request.reference.as_bytes());
    hex_lower(&hasher.finalize())
}

fn receipt_hash(previous: &str, request: &SpendRequest) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"warden-spend-receipt-v1\0");
    hash_field(&mut hasher, previous.as_bytes());
    hash_field(&mut hasher, request.quote_sha.as_bytes());
    hash_field(&mut hasher, request.session.0.as_bytes());
    hash_field(&mut hasher, request.familiar.0.as_bytes());
    hash_field(&mut hasher, request.currency.as_bytes());
    hasher.update(request.amount.get().to_be_bytes());
    hash_field(&mut hasher, request.payee.as_bytes());
    hash_field(&mut hasher, request.reference.as_bytes());
    hex_lower(&hasher.finalize())
}

fn hash_field(hasher: &mut Sha256, value: &[u8]) {
    hasher.update((value.len() as u64).to_be_bytes());
    hasher.update(value);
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
    use super::{Cents, DeterministicGate, SpendBudget, SpendGate, SpendRequest, Verdict};
    use warden_core::{FamiliarId, SessionId};

    fn allow(_request: &SpendRequest, _budget: &SpendBudget) -> Option<Verdict> {
        Some(Verdict::Allow)
    }

    fn request(amount: i64, quote: char, reference: &str) -> SpendRequest {
        SpendRequest {
            session: SessionId("session-1".to_owned()),
            familiar: FamiliarId("familiar-1".to_owned()),
            payee: "vendor-a".to_owned(),
            currency: "USD".to_owned(),
            amount: Cents::new(amount).expect("test amount should be valid"),
            quote_sha: quote.to_string().repeat(64),
            reference: reference.to_owned(),
            llm_score: 1.0,
        }
    }

    fn gate() -> DeterministicGate {
        let budget = SpendBudget::new(
            "USD".to_owned(),
            Cents::new(1_000).expect("valid budget"),
            Cents::new(200).expect("valid floor"),
            ["vendor-a".to_owned()],
        )
        .expect("valid budget");
        DeterministicGate::new(budget).with_rule(allow)
    }

    #[test]
    fn negative_money_is_rejected_at_the_type_boundary() {
        assert!(Cents::new(-1).is_err());
    }

    #[test]
    fn safe_spend_debits_budget_and_chains_receipts() {
        let mut gate = gate();
        let first = gate
            .settle(&request(100, 'a', "first"))
            .expect("first spend should settle");
        let second = gate
            .settle(&request(200, 'b', "second"))
            .expect("second spend should settle");

        assert_eq!(gate.budget().remaining().get(), 700);
        assert_eq!(second.prev_hash, first.this_hash);
        assert_ne!(second.this_hash, first.this_hash);
    }

    #[test]
    fn replay_and_duplicate_reference_are_denied() {
        let mut gate = gate();
        let original = request(100, 'a', "same");
        gate.settle(&original)
            .expect("first settlement should pass");

        assert!(gate.settle(&original).is_err());
        assert!(matches!(
            gate.authorize(&request(100, 'b', "same")),
            Verdict::Deny { .. }
        ));
    }

    #[test]
    fn reserve_floor_and_allowlist_are_enforced_before_custom_rules() {
        let mut disallowed = request(100, 'a', "x");
        disallowed.payee = "attacker".to_owned();
        assert!(matches!(
            gate().authorize(&disallowed),
            Verdict::Deny { .. }
        ));
        assert!(matches!(
            gate().authorize(&request(900, 'a', "x")),
            Verdict::Deny { .. }
        ));
    }

    #[test]
    fn no_rule_defaults_to_deny() {
        let budget = SpendBudget::new(
            "USD".to_owned(),
            Cents::new(1_000).expect("valid budget"),
            Cents::zero(),
            ["vendor-a".to_owned()],
        )
        .expect("valid budget");
        let gate = DeterministicGate::new(budget);
        assert!(matches!(
            gate.authorize(&request(100, 'a', "x")),
            Verdict::Deny { .. }
        ));
    }

    #[test]
    fn currency_is_bound_to_the_budget() {
        let mut other_currency = request(100, 'a', "x");
        other_currency.currency = "EUR".to_owned();
        assert!(matches!(
            gate().authorize(&other_currency),
            Verdict::Deny { .. }
        ));
    }

    #[test]
    fn model_scores_are_bounded_and_non_finite_values_fail_low() {
        assert_eq!(DeterministicGate::clamp_score(-10.0), 0.0);
        assert_eq!(DeterministicGate::clamp_score(0.5), 0.5);
        assert_eq!(DeterministicGate::clamp_score(10.0), 1.0);
        assert_eq!(DeterministicGate::clamp_score(f32::NAN), 0.0);
    }
}
