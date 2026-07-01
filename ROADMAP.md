# warden — The Plan, A→Z

> From wooden cogs to machined parts. [ARCHITECTURE.md](ARCHITECTURE.md) is the *shape*; this is the *order*.
> One thesis: **compose the best-at pattern per subsystem behind ONE hub chokepoint, shipped as opt-in warded mode.**

## Build order

### A · Foundation — the seams
- `warden-core` ✓ · `warden-daemon` (the hub: single spawn chokepoint) · `warden-identity` · `warden-ledger`
- **done =** a warded turn can be denied/allowed, attributed to a familiar, and durably recorded — even with `todo!()` organs.
- port: coven `pty_runner.rs:307` · coven familiar · cyberware/cortex-governor hash-chained ledger

### B · Governance — deep anchor #1
- `warden-policy` · `warden-spend`
- **done =** fail-closed tri-state policy gates every `ActionRequest`; the money number is code-owned, the LLM only scores.
- port: omnigent `engine.py:230-358` · arbiter/cyberware/pio "clamp-the-model"

### C · Containment
- `warden-egress` (lightest — httpjail is already Rust) · `warden-sandbox` · `warden-runtime`
- **done =** a warded child runs inside netns+DNAT egress + an OS sandbox, on a chosen backend (local → coder workspace).
- port: coder/httpjail · omnigent bwrap/seatbelt + coder/portabledesktop · mux `Runtime.ts` + coder/coder

### D · Harness & wire
- `warden-harness` · `warden-acp` · `warden-gateway`
- **done =** N agent CLIs behind one adapter (stream-json / PTY / screen-scrape); ACP wire; a governance-first LLM gateway.
- port: coven `harness.rs` + agentapi + omnigent · coder/acp-go-sdk · coder/aibridge + 9router

### E · Memory — deep anchor #2
- `warden-ann` (real HNSW) · `warden-memory` (cycle-decay + attestation + authority marker, over `warden-ann`)
- **done =** trust-first memory: forgets on disuse, drops fabricated specifics, enforces pinned authority (40%→100%).
- port: coder/hnsw `graph.go:82-202` · resonant-lattice `store_dream/attestation/recall`

### F · Work & surface
- `warden-orchestrator` · `warden-cli` · (cockpit GUI = external TS/Tauri, the coven-cave analog)
- **done =** a durable job/flow queue; an operator can drive the whole substrate from a terminal.
- port: windmill (already Rust — adapt) · coven cli

### Z · Integration
- Wire every spoke through the hub; run an end-to-end warded turn; add checkpoint/durability. Then the **halcynoia seam** — a spoke could stream substrate events over MoQ (see below).

## Status (live)
`core` + `daemon` + `policy` + `egress` + `spend` + `memory` + `acp` = stub ✓ · `identity` · `ledger` · `sandbox` · `runtime` · `harness` · `gateway` · `ann` · `orchestrator` · `cli` = **materializing** (one agent per spoke, reading its source repo). Members get finalized when the pass lands.

## Adjacent projects — separate repos, linked (NOT in this workspace)
- **halcynoia** — Solana realtime × MoQ remix → `E:\daily\2026\june\halcynoia\CONCEPT.md`
- **creative / narrative universe** → `…\canonical5\docs\Mrrrglglglgl!` (worldbuilding; its own track)
