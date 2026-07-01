# Deep Code Review

Review date: 2026-06-30 (America/Edmonton)

## Fixed in this branch

| Severity | Finding | Resolution |
|---|---|---|
| Critical | 39 security-sensitive `todo!()` paths compiled and then panicked at runtime | Replaced with real implementations or explicit `Error::NotImplemented` failures |
| Critical | The advertised daemon chokepoint was private, unused, returned `()`, and never accepted a command | Added a public library API returning `Result<Child>` with tested policy/sandbox/egress ordering |
| High | Default configuration silently selected unwarded execution | Replaced the boolean with `ExecutionMode`; default is `Warded` |
| High | Policy comments promised hard-deny precedence, but the design was first-match, order-sensitive, and unable to represent layer failures | Implemented `Deny > Ask > Allow > default Deny`; layer errors become deny verdicts |
| High | Ledger callers supplied sequence, timestamp, previous hash, and entry hash | Added `NewLedgerEvent`; ledger-owned metadata is no longer caller input |
| High | Identity anchors were only 32 bits, did not require issuer binding, and were described as unforgeable | Increased to 128 bits, bound issuer plus subject, and added validation |
| High | Runtime `Debug` exposed forwarded secrets; tool/LLM bodies were also printable | Added redacted debug implementations |
| High | Spend amounts allowed negatives, had no currency boundary, trusted caller fingerprints, and had no replay state | Added a non-negative money type, currency-bound budgets, internal fingerprints, allowlists, reserve checks, quote replay guards, and receipt chaining |
| High | ACP barrier fields could not change through `&self`, so the promised concurrency behavior was impossible | Implemented mutex/condvar state, bounded waits, disconnect handling, and out-of-order completion tracking |
| Medium | JSON-RPC numeric ids had no canonicalization and could be spoofed by alternate spellings | Added bounded exact decimal normalization |
| Medium | Every crate suppressed dead/unused warnings; strict Clippy and rustdoc failed | Removed blanket suppression, added workspace lints, and fixed all warnings |
| Medium | Tests passed because there were zero tests | Added regression tests across the implemented behavior |
| Medium | Docs disagreed on tiers, crate counts, readiness, and a fabricated Modal backend | Rewrote docs against disk reality and removed Modal |
| Medium | Cargo declared dual licensing but the repository had no license files | Added MIT and Apache-2.0 license texts |

## Remaining critical risk

1. `NetnsJail`, `BwrapSandbox`, and `SeatbeltSandbox` are unavailable. There is no real containment.
2. JWT/OIDC verification is unavailable. `FamiliarId` values are not authenticated by this repository.
3. SQLite ledger/checkpoint storage is unavailable. Audit records are not durable or tamper-evident.
4. The daemon binary is not a daemon and has no RPC/configuration/approval wiring.
5. Runtime, gateway, HNSW, memory, and orchestrator backends are unavailable.
6. `ActionKind::ToolCall` and gateway bodies remain opaque JSON strings. They are redacted, but validation must occur at a protocol boundary.
7. Explicit `ExecutionMode::Unwarded` remains a public escape hatch and needs deployment policy around its use.
8. The screen-scrape fallback is inherently lossy and must not drive security decisions.
9. The many `PORT FROM` provenance claims were not reproducible from this repository because source snapshots, commit SHAs, and license notices are absent.

## Required before a production claim

- rootless Linux containment integration tests, including raw socket and DNS escape attempts
- durable ledger adversarial tests and independently protected checkpoints
- token algorithm/key-confusion and JWKS rotation tests
- fuzzing for JSON-RPC ids, protocol frames, canonical ledger encoding, and snapshot loaders
- secret-zeroization and crash-report/logging review
- pinned source provenance and license compatibility review for every ported implementation
