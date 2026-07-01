# warden — Architecture (SCAFFOLD / the shape)

> A Rust-purist unified agent substrate that **composes the best-at pattern per subsystem** from the
> june/29 teardown of 64+ repos — it does **not** rewrite 200 repos. This doc is the visual shape;
> the code is stubs to expand later.
>
> **Hub & spokes:** `warden-daemon` is the **hub** — the one spawn chokepoint everything converges on — and every subsystem is a **spoke** under `spokes/` that plugs into it.

```
┌──────────────────────────────────────────────────────────────────────────────────┐
│  NORTHSTAR: everything in Rust.                                                     │
│  The Go/TS winners are TRANSLATED in crate-by-crate. Stub the shape now, fill later.│
│  Discipline (from the bridge plan): find the ONE chokepoint, attach containment ONCE.│
└──────────────────────────────────────────────────────────────────────────────────┘
```

## Shape at a glance — the crate graph, tiered

```
warden/  (cargo workspace)
│
├─ tier 0 · CORE ──────────────────────────────────────────────────────────────────
│   warden-core        shared vocab: SessionId·FamiliarId·Verdict·events·wire   [✓ stub]
│   warden-daemon ★    THE single spawn chokepoint + warded-mode wiring         [✓ stub]  ← coven pty_runner.rs:307
│
├─ tier 1 · GOVERNANCE  (deep anchor #1) ──────────────────────────────────────────
│   warden-policy      fail-closed tri-state ALLOW/DENY/ASK + approval          [✓ stub]  ← omnigent engine.py
│   warden-identity    portable first-class "familiar" identity                 [· roster] ← coven familiar
│   warden-ledger      durable harness-agnostic policy/event ledger             [· roster] ← coven + hermes-plus-substrate
│
├─ tier 2 · CONTAINMENT ───────────────────────────────────────────────────────────
│   warden-egress      strong-tier netns+DNAT egress jail                       [✓ stub]  ← coder/httpjail   (RUST)
│   warden-sandbox     bwrap+seccomp / seatbelt + process supervision           [· roster] ← omnigent + coder/portabledesktop  (GO→PORT)
│   warden-runtime     exec-env backends local/docker/coder/daytona/modal       [· roster] ← mux + coder/coder                 (GO/TS→PORT)
│
├─ tier 3 · HARNESS + WIRE ────────────────────────────────────────────────────────
│   warden-harness     adapter trait: stream-json · PTY · screen-scrape         [· roster] ← coven + agentapi + omnigent  (GO→PORT)
│   warden-gateway     LLM gateway: central-key · masked usage · MCP inject      [· roster] ← coder/aibridge + 9router     (GO→PORT)
│   warden-acp         ACP wire: ordered-notification barrier + id keying        [· roster] ← coder/acp-go-sdk             (GO→PORT)
│
├─ tier 4 · MEMORY  (deep anchor #2) ──────────────────────────────────────────────
│   warden-memory      cycle-decay + 2-channel attestation + authority marker   [✓ stub]  ← resonant-lattice-memory
│   warden-ann         real sub-linear HNSW index substrate                     [· roster] ← coder/hnsw  (~1k Go LOC → PORT)
│
├─ tier 5 · WORK ──────────────────────────────────────────────────────────────────
│   warden-orchestrator  postgres/sqlite-queue job/flow FSM + nsjail            [· roster] ← windmill   (RUST-NATIVE)
│   warden-spend         deterministic spend gate (LLM scores, code pays)       [· roster] ← arbiter/cyberware/pio + Authari  (PATTERN)
│
└─ tier 6 · SURFACE ───────────────────────────────────────────────────────────────
    warden-cli         operator CLI                                             [· roster]
    (cockpit GUI = the coven-cave analog — TS/Tauri, intentionally NOT in this Rust workspace)

  ★ = the heart.    [✓ stub] materialized now.    [· roster] specified, `cargo new` next.
```

## A warded turn — data flow

```
 agent turn ─▶ warden-daemon :: spawn_piped_with_observer      ◀── the ONE chokepoint
                     │  warded_execution ?
           false ────┴──── true
             │                 │
        plain spawn      warden-policy.evaluate(req) ─▶ Verdict
        (delegation-           ├── Allow ─▶ continue
         first stance,         ├── Ask   ─▶ warden-approval card ─▶ (human)
         unchanged)            └── Deny  ─▶ HALT   (fail closed = default posture)
                                    │ Allow
                                    ▼
                          warden-sandbox.wrap(cmd)          (bwrap/seccomp/seatbelt)
                                    ▼
                          warden-egress.spawn_jailed(cmd)   (netns + nftables DNAT — NOT an env proxy)
                                    ▼
                          harness runs ─▶ events ─▶ warden-ledger  (durable, append-only)
                                                 └▶ warden-memory  (attest ▸ reinforce ▸ dream-cycle)
```

## Port-from sources — the translate-later table

| Subsystem | crate | Source repo | Key anchor | Lang | Status |
|---|---|---|---|---|---|
| Chokepoint | `warden-daemon` | coven | `pty_runner.rs:307` | Rust | port |
| Policy | `warden-policy` | omnigent | `runtime/policies/engine.py:230-358` | Py | pattern→port |
| Egress | `warden-egress` | **coder/httpjail** | `src/jail/linux/mod.rs`, `dns.rs:11` | **Rust** | **lightest** |
| Sandbox | `warden-sandbox` | omnigent + coder/portabledesktop | bwrap/seccomp; `pd/internal/…` | Py/Go | port |
| Runtime | `warden-runtime` | mux + coder/coder | `Runtime.ts` 7-backend | TS/Go | port |
| Gateway | `warden-gateway` | coder/aibridge (+ 9router) | `intercept/credential.go`, `mcp/tool.go` | Go | port |
| Memory | `warden-memory` | resonant-lattice-memory | `store_dream.py`, `attestation.py`, `recall.py` | Py | port |
| ANN | `warden-ann` | coder/hnsw | `graph.go:82-202` | Go | port |
| Orchestrator | `warden-orchestrator` | windmill | Postgres-queue FSM | **Rust** | adapt |
| Spend | `warden-spend` | arbiter/cyberware/pio + Authari | "clamp-the-model" | mixed | pattern |
| ACP | `warden-acp` | coder/acp-go-sdk | `connection.go:425-830` | Go | port |

Sources live at `../repos/<name>` and `../analysis/<name>.md` (+ `../analysis/coder/`).

## Stub legend — how to expand

- **`[✓ stub]`** — a crate exists with real traits/types + `todo!()` bodies + `// PORT FROM:` doc comments. Fill the `todo!()`s to grow it.
- **`[· roster]`** — specified in the workspace `Cargo.toml` comments + the table above. `cargo new spokes/warden-<x> --lib`, copy an anchor crate's stub pattern, add to `members`.
- Every stub carries its **port-from file:line** in the module doc comment, so translation is a lookup, not a redesign.

## The one non-negotiable

`warden-daemon`'s single spawn site is the whole thesis: **one chokepoint, containment attaches once.** Omnigent re-implements isolation across ~19 adapters; warden does it in one place. Everything else is a layer that plugs into that seam. If a change would create a *second* spawn path, it's wrong.
