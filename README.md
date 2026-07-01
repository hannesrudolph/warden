# warden

Experimental Rust workspace for a governed agent-execution substrate.

> **Security status:** this repository is not a production sandbox. Linux
> namespaces/nftables, bwrap/seccomp, macOS seatbelt, durable ledger storage,
> JWT/OIDC verification, provider routing, HNSW, and the daemon RPC surface are
> not implemented. Those paths return explicit `Error::NotImplemented` values.

The workspace has one hub (`warden-daemon`) and 15 subsystem crates under
`spokes/`. The daemon library exposes the single supported process-spawn
chokepoint. Warded execution is the default; unwarded execution requires an
explicit `ExecutionMode::Unwarded` configuration.

## Implemented and tested

- fail-closed policy aggregation: `Deny > Ask > Allow > default Deny`
- daemon spawn chokepoint ordering and deny/ask short-circuit behavior
- redaction of tool arguments, runtime environment values, and LLM request bodies
- issuer-bound 128-bit identity anchors, character validation, and RFC 7636 PKCE S256
- JSON-RPC id canonicalization and a bounded notification-ordering barrier
- currency-bound in-memory spend allowlists, budget floors, replay protection, and receipt hashing
- domain-separated ledger entry hashing with caller-owned metadata removed
- screen-diff fallback, authority-marker formatting, credential masking, and TCP readiness polling
- explicit unavailable errors instead of panic stubs

## Not implemented

- real egress confinement (`netns`, DNS interception, nftables)
- OS sandboxing (`bwrap`, seccomp, seatbelt)
- persistent ledger/checkpoints and payment settlement
- HS256/OIDC token verification and JWKS fetching
- runtime providers, LLM gateway routing, MCP execution, HNSW, and job queues
- daemon service/RPC transport and functional operator commands

See [CODE-REVIEW.md](CODE-REVIEW.md) for the review findings and residual risk,
[ARCHITECTURE.md](ARCHITECTURE.md) for boundaries, and
[ROADMAP.md](ROADMAP.md) for the implementation order.

## Validate

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

## License

Licensed under either Apache-2.0 or MIT, at your option.
