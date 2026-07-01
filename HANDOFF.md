# Project Handoff — warden (unified Rust agent substrate)

> **Purpose of this document.** Clean-room handoff. You (the next agent) have no prior context. Everything you
> need is below — read top to bottom, then continue the build from Section 6. The workspace already compiles
> (`cargo check --workspace` = green). Companion docs: [ARCHITECTURE.md](ARCHITECTURE.md) (the shape),
> [ROADMAP.md](ROADMAP.md) (the A→Z build order).

---

## 1. The core idea (one sentence)
A **Rust-purist agent substrate** that composes the single *best-at* pattern from each of ~64 torn-down agent tools into one **hub-and-spoke** workspace, where every agent launch converges on **ONE chokepoint** so containment/policy attach exactly once.

## 2. Why this exists (why it's different)
- **omnigent** (Python) has full governance but re-implements isolation across ~19 adapters.
- **OpenCoven's coven daemon** has ONE spawn chokepoint but *delegates governance away* (it can even bypass permissions).
- **The insight:** take coven's single chokepoint and attach omnigent-grade containment there *once* — then repeat that "find the winner, port it once" move for every subsystem.
- It is **not a rewrite of 200 repos.** It is a composition of ~12 proven patterns behind one seam. The evidence for each pick is the june/29 teardown (Section 7).

## 3. The pieces (hub + spokes)
- **HUB — `warden-daemon`:** the single spawn chokepoint (`spawn_piped_with_observer`). `warded_execution = false` → plain spawn (coven's stance, unchanged); `true` → policy → sandbox → egress. **If a change creates a SECOND spawn path, it's wrong.**
- **SPOKES (16, under `spokes/`)** — each a compiling stub with real `// PORT FROM: file:line` cites: `core · identity · ledger · policy · spend · egress · sandbox · runtime · memory · ann · acp · harness · gateway · orchestrator · cli` (+ daemon).
- **Star topology:** every spoke depends on `warden-core` **only**; cross-spoke composition happens at the hub, never spoke-to-spoke.

## 4. Decisions locked in
1. **Northstar = Rust-purist.** Go/TS winners are translated in crate-by-crate. The port-from `file:line` lives in each spoke's module doc comment → translation is a *lookup*, not a redesign.
2. **Hub-and-spoke, one chokepoint.** Containment attaches once, not per-adapter.
3. **Warded mode is opt-in** (default off). Off preserves delegation-first; on attaches the containment stack.
4. **Fail closed.** Every gate returns tri-state `Verdict` (Allow / Deny / Ask); only `Allow` proceeds; default posture is Deny.
5. **Compose, don't rewrite.** Each spoke ports the ONE best-at implementation (cited), not a survey of options.

## 5. State — built vs open
- **Built:** all 16 spokes materialized as source-grounded stubs; `cargo check --workspace` passes (exit 0). Shape + order docs exist.
- **Open:** every spoke *body* is `todo!()`. The work is filling those in ROADMAP order, each by translating its cited source (e.g. `warden-egress` ← coder/httpjail netns+DNAT; `warden-memory` ← resonant-lattice `store_dream.py`).

## 6. The minimal next loop to build first
Make **ONE warded turn real, end-to-end** (Linux). Smallest honest slice:
1. **`warden-daemon`** — implement the plain-spawn path + the warded branch (PTY spawn of a child).
2. **`warden-policy`** — one hard-coded deny-list layer so `evaluate()` returns a real `Allow`/`Deny`.
3. **`warden-egress`** — port httpjail's `NetnsJail::spawn_jailed` (netns + nftables DNAT). Lightest port — httpjail is already Rust.

Wire those three at the hub so `warded_execution = true` runs a child *inside an egress jail after a policy check*. **That proves the seam; every other spoke layers onto it.** Success test: a warded child cannot reach a host that isn't on the allowlist.

## 7. Where everything lives
- **The substrate:** `E:\daily\2026\june\29\warden\` (this workspace).
- **The evidence base:** `..\` (the june/29 teardown) — `repos/`,`repos2/` (cloned sources), `analysis/`,`analysis2/` (per-repo teardowns), `FEATURES-INDEX.md`, `ADVERSARIAL-TEARDOWN.md`, `HERMES-HACKATHON-TEARDOWN.md`, and **`analysis/coder-org-collection.md`** (the Coder org — httpjail/hnsw/aibridge/agentapi/coder-coder are several spokes' sources).
- **Adjacent, separate projects (linked, not spokes):**
  - `halcynoia` — Solana realtime × MoQ remix → `E:\daily\2026\june\halcynoia\CONCEPT.md`.
  - **concept-addressed codebase overlay** (the "github/wiki fusion": a wiki graph that governs code, prompts address concept-nodes) → `…\canonical5\docs\Mrrrglglglgl!\PROJECT_HANDOFF.md`. **Candidate future spoke** `warden-overlay` (sits near memory/gateway) *or* its own repo.

## 8. What to hand the next agent after this
Once the minimal warded turn runs, the next handoff should report: which spoke bodies are real vs still `todo!()`, the first end-to-end warded-turn demo (a child blocked from a non-allowlisted host), and any spoke whose cited source turned out to beat the current pick.
