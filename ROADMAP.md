# Roadmap

## Completed hardening baseline

- secure warded default with explicit unwarded compatibility mode
- real, testable daemon spawn chokepoint
- order-independent fail-closed policy aggregation
- panic stubs replaced by structured unavailable errors
- identity, ACP, spend, ledger-hash, redaction, and helper regression tests
- consistent seven-tier documentation and strict CI validation

## Phase 1: prove one contained Linux process

1. Implement an exact host/tool allowlist policy with one-time approval grants.
2. Port and test `bwrap` plus seccomp command wrapping.
3. Port the `netns`/nftables/DNS egress jail and orphan cleanup.
4. Wire a concrete harness command through the daemon chokepoint.
5. Add rootless Linux integration tests that prove blocked raw sockets, DNS, and child egress.

**Exit criterion:** a warded child can access one allowlisted destination and
cannot reach a non-allowlisted IP or hostname through direct sockets, DNS, or a
descendant process.

## Phase 2: durable governance

1. Implement SQLite ledger transactions and an independently protected checkpoint.
2. Record policy decisions before and after execution with a stable canonical encoding.
3. Add crash/torn-write, edit/recompute, tail-deletion, and multi-process contention tests.
4. Implement short-lived, single-use approval grants bound to the exact action digest.

## Phase 3: identity and protocol

1. Implement HS256 verification with issuer/audience/expiry/reserved-subject checks.
2. Implement OIDC discovery, bounded JWKS caching, algorithm pinning, and key rotation.
3. Build the ACP stdio transport around the existing id and notification primitives.
4. Add malformed-token, key-confusion, oversized-input, disconnect, and timeout tests.

## Phase 4: runtimes, gateway, and harnesses

Implement each provider behind the existing interfaces with no fallback from an
isolated backend to `Local`. Validate credential stripping, prompt/body redaction,
MCP tool namespacing, provider cooldowns, process cleanup, and secret handling.

## Phase 5: memory, ANN, queue, and operator surface

Implement bounded HNSW persistence, durable memory/attestation, the transactional
job queue, daemon RPC transport, and functional CLI commands. Add fuzzing and
property tests before marking any wire or persistence format stable.
