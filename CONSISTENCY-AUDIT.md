# Warden Corpus — Consistency & Citation-Soundness Audit

> Adversarial cross-check of the whole warden corpus for **consistency** (do any two claims
> contradict) and **citation soundness** (does each spoke's `// PORT FROM: file:line` faithfully
> match its cited teardown source). Run 2026-07-01. Method: 6 extractors (258 claims / 6 clusters)
> → 4 contradiction-hunt lenses → adversarial verify (default-refute, re-read the files) →
> synthesis. 30 agents; 19 candidates verified; **15 survived** (5 HIGH · 8 MEDIUM · 2 LOW).
> Corpus audited: warden governing docs + 16 spoke sources + halcynoia + the june/29 teardown
> ground truth (analysis/, analysis/coder/, analysis2/, the 3 top-level teardowns) + the
> cross-session memory record.

---

### 1. Verdict

The warden corpus is **internally inconsistent at the topology layer and does NOT cohere toward halcynoia as a final target.** Of 19 candidate findings adversarially verified, 15 survived (5 HIGH, 9 MEDIUM, 2 LOW — note two survivors that overlap on the tier split are counted once each below). The dominant defect is a **tiering schism**: the two governing docs (Cargo.toml, ARCHITECTURE.md) impose two incompatible tier taxonomies (9 tiers vs 7 tiers) over the identical 16-crate set, and `warden-spend` alone is assigned three mutually exclusive tiers across three source docs — so no spoke past tier 2 has a stable, citable tier number. Separately, the framing premise that **"halcynoia is the repo's final target" is an orphan claim**: it appears in zero warden docs, zero halcynoia docs, and is entirely absent from the cross-session memory record that supposedly captures the vision — while every doc that *does* mention halcynoia unanimously demotes it to a "separate, adjacent, NOT-a-spoke" repo linked only by one speculative future `moq-transport` seam. Citation soundness is **mostly sound with narrow gaps**: nearly every spoke's PORT-FROM resolves to a real `analysis/*.md` or `repos/*` source, but three cites are defective — `warden-identity` anchors its load-bearing account-anchor model on a file (`world-identity-plan.md`) absent from the declared evidence base; `warden-runtime` fabricates a "Modal" backend for blink (which has exactly three); and the memory's "routing→9router" winner-entry is uncaveated for a repo the teardown marks DO-NOT-STEAL. Bottom line: the *substance* (spoke stubs, PORT-FROM lineage, hub/spoke discipline) is coherent, but the *bookkeeping* (tier numbers, stub counts, hub/spoke count) drifts across docs and the halcynoia "final target" premise is unsupported.

### 2. Surviving findings (severity-ranked)

| # | Sev | Kind | One-line | Sources | One-line fix |
|---|-----|------|----------|---------|--------------|
| 1 | HIGH | contradiction | `warden-spend` assigned 3 exclusive tiers (MONEY / WORK / Tier-2 containment) | Cargo.toml L24 vs ARCHITECTURE.md L45-47 vs warden-spend/lib.rs:2 | Adopt ARCHITECTURE's tier-5 WORK everywhere; fix Cargo + lib.rs headers |
| 2 | HIGH | contradiction | Two tier schemes: Cargo.toml 9 tiers (0-8) vs ARCHITECTURE.md 7 tiers (0-6) over same crates | Cargo.toml L13-37 vs ARCHITECTURE.md L22-51 | Canonicalize one 7-tier scheme; renumber Cargo comments crate-for-crate |
| 3 | HIGH | contradiction | "halcynoia = final target" contradicted by every doc (separate/adjacent/not-a-spoke) | lens premise vs HANDOFF L46 / ROADMAP L44-45 / halcynoia CONCEPT L3,40 / README L9 | Reframe: halcynoia = adjacent repo + speculative MoQ seam; target = end-to-end warded turn |
| 4 | HIGH | missing_link | "final target" phrase grounded nowhere; halcynoia entirely absent from memory record | memory omnigent-opencoven-bridge-vision.md vs lens premise | Drop framing; if northstar, add explicit statement to memory (currently omits halcynoia) |
| 5 | MED | contradiction | (dup lens of #2) tier count 9 vs 7 — structural lens | Cargo.toml L13-37 vs ARCHITECTURE.md L22-51 | Same as #2 — one canonical tiering |
| 6 | MED | contradiction | (dup lens of #1) spend in MONEY vs WORK-next-to-orchestrator | Cargo.toml L24-25 vs ARCHITECTURE.md L45-47 | Split spend back to its own MONEY heading OR fold consistently; reconcile numbering |
| 7 | MED | contradiction | Materialized stub count: 5 (README/ARCH) vs 7 (ROADMAP adds spend+acp) | README L13 / ARCH [✓ stub] tags vs ROADMAP L42 | Sync all three to disk reality (all 16 stubbed); pick one count |
| 8 | MED | contradiction | `warden-daemon` = "hub not a spoke" yet counted in "16 spokes" and lives under spokes/ | ARCH L7 / HANDOFF L20 vs HANDOFF L21 / Cargo.toml L15 | Reword to "15 spokes + 1 hub (16 crates)" |
| 9 | MED | contradiction | Memory crowns 9router "routing winner" uncaveated; teardown marks it DO-NOT-STEAL, warden ports aibridge | memory L18 vs ADVERSARIAL-TEARDOWN §T / 9router.md / warden-gateway lib.rs:3-11 | Caveat memory L18: 9router = translator/fallback ONLY; gateway seat = aibridge |
| 10 | MED | soundness_gap | `warden-identity` PORT-FROM (world-identity-plan.md) absent from declared evidence base | warden-identity lib.rs:13-14,20 vs HANDOFF L44-45 + filesystem | Copy doc into analysis/ or re-anchor cite to in-corpus coven source |
| 11 | MED | soundness_gap | `warden-runtime` invents "Modal" backend for blink; blink has exactly 3 (Docker/Coder/Daytona) | warden-runtime lib.rs:21,30 vs analysis/coder/blink.md:18,29 | Delete Modal variant; match line-11's own 3-backend cite |
| 12 | MED | contradiction | (dup lens of #7) stub count 5 vs 7 — thesis-semantic lens | README L13 / ARCH L24-42 vs ROADMAP L42 | Same as #7; note disk shows all 16 stubbed so both counts undercount |
| 13 | MED | soundness_gap | Sole warden→halcynoia link (ROADMAP Z) is hypothetical + directionally reversed + parked last | ROADMAP L39 / HANDOFF L46-47 vs halcynoia CONCEPT L36-40 / README L9 | Describe as two independent repos + hypothetical shared crate, not target routing |
| 14 | LOW | soundness_gap | "every spoke depends on warden-core only" self-includes warden-core (a spoke) → ill-formed | HANDOFF L21 vs HANDOFF L22 / Cargo.toml L57 | Reword "every *other* spoke depends on core (core = depless root)" |
| 15 | LOW | contradiction | GOVERNANCE tier (Cargo: policy+identity+ledger) ≠ ROADMAP phases; name+"deep anchor #1" collide | Cargo.toml L16-19 vs ROADMAP L8-16 | Rename ROADMAP phase B or drop the duplicated "deep anchor #1"/"Governance" label |

### 3. HIGH / MEDIUM findings — detail

#### #1 (HIGH) — `warden-spend` has three mutually exclusive tiers
- **Cargo.toml** (verified L24): `# ── tier 3 · MONEY ──` immediately over `"spokes/warden-spend"`; WORK is a *separate* tier 7.
- **ARCHITECTURE.md** L45-47: `├─ tier 5 · WORK ──` then `warden-orchestrator …` then `warden-spend  deterministic spend gate` — folded into WORK; **no MONEY tier exists** (grep MONEY in ARCHITECTURE = 0 hits).
- **warden-spend/src/lib.rs:2** (verified verbatim): `//! CODE owns the money number.  Tier-2 containment, money edge.` — a **third** value, and in both governing docs tier 2 = CONTAINMENT, which contains no spend crate.
- **Conflict**: one crate, three exclusive tiers, from three docs meant to describe one topology; the crate's own header matches neither doc. **Fix**: adopt ARCHITECTURE's tier-5 WORK; update Cargo.toml's "tier 3 · MONEY" comment and lib.rs:2's "Tier-2 containment" header to match.

#### #2 / #5 (HIGH/MED) — two incompatible tier schemes over one crate set
- **Cargo.toml** (verified) — 9 tiers 0-8: CORE, GOVERNANCE, CONTAINMENT, MONEY, MEMORY, PROTOCOL, HARNESS-ABSTRACTION, WORK, SURFACE.
- **ARCHITECTURE.md** (verified) — 7 tiers 0-6: CORE, GOVERNANCE, CONTAINMENT, **HARNESS + WIRE**, MEMORY, WORK, SURFACE.
- **Divergences**: `warden-acp` = tier 5 PROTOCOL (Cargo) vs tier 3 HARNESS+WIRE (ARCH); `warden-orchestrator` = tier 7 WORK vs tier 5 WORK; harness/gateway = tier 6 vs tier 3. Every tier number from 3 onward shifts. **Fix**: canonicalize ARCHITECTURE's 7-tier scheme; renumber Cargo's member-comment headers crate-for-crate so any tier-number cross-reference is unambiguous.

#### #3 (HIGH) — halcynoia is NOT the final target
- **HANDOFF.md** L46: heads its list `Adjacent, separate projects (linked, not spokes):` incl. halcynoia; §6/§8 set warden's actual target = "Make ONE warded turn real, end-to-end."
- **ROADMAP.md** L44: `Adjacent projects — separate repos, linked (NOT in this workspace)`; only in-order mention is final step Z: "Then the halcynoia seam — a spoke *could* stream substrate events over MoQ."
- **halcynoia/CONCEPT.md** L40: "Independent repo. Not a warden spoke today." **README** L9: "a shared `moq-transport` crate is a possible seam later, not today."
- **Conflict**: "final target" implies convergence/destination; the corpus uniformly frames halcynoia as separate, out-of-workspace, out-of-build-order, deferred, speculative. **Fix**: reframe premise — halcynoia = adjacent repo linked by one speculative future `moq-transport` seam; warden's final target = an end-to-end warded turn. **[DECISION — owner]**: the owner has now *declared* halcynoia the final target, so this contradiction is resolved by choice, not mechanically — either update the docs to make warden actually route toward halcynoia (promote the MoQ seam from step Z to a stated goal), or retract the "final target" framing.

#### #4 (HIGH) — "final target" is ungrounded; halcynoia absent from memory
- **memory** (omnigent-opencoven-bridge-vision.md): 0 occurrences of "halcynoia"; its northstar is "RUST-PURIST" and its candidate 17th spoke is `warden-overlay` — halcynoia verifiably absent.
- **"final target" phrase**: appears in zero warden and zero halcynoia docs (corpus grep hits only unrelated files).
- **Conflict**: if halcynoia were the keystone target, the vision doc enumerating northstar/spokes/reframe would name it; it does not, and the only two routing docs (ROADMAP Z, HANDOFF §7) demote it to a deferred optional seam. **Fix**: drop the framing; if it is meant to be a northstar, add an explicit statement to the memory record, which currently omits it entirely.

#### #6 (MED) — spend MONEY vs WORK (structural lens)
Same underlying split as #1: Cargo.toml makes spend the sole member of tier 3 MONEY; ARCHITECTURE folds it into tier 5 WORK beside orchestrator, with no MONEY tier at all. Both are non-normative scaffold comments (doc-vs-doc drift, not a code defect). **Fix**: split spend back under its own MONEY heading in ARCHITECTURE OR reconcile numbering so both docs agree.

#### #7 / #12 (MED) — materialized-stub count: 5 vs 7
- **README.md** L13/L20: "Materialized now (`[✓ stub]`): core, daemon, policy, egress, memory"; "cargo build # builds the 5 anchor stubs"; spend+acp listed under `[· roster]`.
- **ARCHITECTURE.md**: `[✓ stub]` on those same 5; `[· roster]` on warden-acp (L39) and warden-spend (L47).
- **ROADMAP.md** L42: "core + daemon + policy + egress + **spend** + memory + **acp** = stub ✓" (7).
- **Ground truth**: HANDOFF L21/L32 + disk show ALL 16 spokes materialized to the same depth (full traits + PORT-FROM + `todo!()`), so both "5" and "7" undercount and the `[· roster]` label is stale. **Fix**: sync README+ARCHITECTURE to disk reality (mark all 16 `[✓ stub]`, change "5 anchor stubs" wording); state the count once.

#### #8 (MED) — daemon is both "hub, not a spoke" and counted in "16 spokes"
- **ARCHITECTURE.md** L7 / **HANDOFF.md** L20: daemon = the HUB, a category distinct from spokes.
- **HANDOFF.md** L21: `SPOKES (16, under spokes/)` — a 15-name backtick list + "(+ daemon)"; Cargo.toml L15 lists `spokes/warden-daemon` as a member; the dir exists.
- **PARTIAL note**: the exact phrase "the hub, not a spoke" is not verbatim (docs say "is the **hub**" + "(+ daemon)"); the hub≠spoke exclusion is by strong implication. The count inconsistency (15 spokes+1 hub vs 16 spokes) is real. **Fix**: reword HANDOFF L21 to "15 SPOKES + 1 HUB (16 crates under spokes/, of which warden-daemon is the hub)".

#### #9 (MED) — memory's "routing→9router" winner is uncaveated
- **memory** L18: flatly "routing→9router" (no caveat).
- **ADVERSARIAL-TEARDOWN.md** §T: 9router = the only provider-ToS-evasion finding in all 17 repos (`claudeCloaking.js` first-party impersonation), plaintext keys/OAuth tokens, default pw `123456`, `/v1/*` open relay by default. **9router.md**: marked "don't steal … ToS-evasion."
- **warden-gateway/src/lib.rs:3-11**: PORT FROM = `coder/aibridge` ("the clean counter to 9router"); 9router relegated to "ALSO:" for two narrow patterns (translator IR + accountFallback); "9router's cloaking = the sin."
- **PARTIAL note**: 9router genuinely *is* best-at the routing *mechanism* (N-format pivot translator); it is simultaneously the worst *security* posture — both hold, so it is not simply "the category's loser." The real defect is a bare uncaveated winner-entry missing the DO-NOT-STEAL flag every downstream doc carries. **Fix**: edit memory L18 → "routing→9router (translator/fallback patterns ONLY — DO-NOT-STEAL its cloaking; gateway/credential seat → coder/aibridge)".

#### #10 (MED) — warden-identity's core cite is outside the evidence base
- **HANDOFF.md** L44-45 declares the evidence base: `..\` (repos/, repos2/, analysis/, analysis2/, FEATURES-INDEX.md + the three teardown .md's) — no `.claude` memory doc.
- **warden-identity/src/lib.rs:13-14,20,36,46,52** cites `world-identity-plan.md` as the load-bearing source for `player_id = sha256(subject)[:8]-<char>` and the "server-derived anchor → unforgeable reputation/economy" rationale.
- **Filesystem**: `world-identity-plan.md` exists nowhere under june/29 except inside the citing lib.rs + build artifacts; the real file is the owner's `.claude` cross-session memory.
- **PARTIAL note**: identity's fail-closed argument *also* cites resolvable `analysis/omnigent.md:34,114`, so this is not its only load-bearing cite — but the account-anchor/unforgeability core rests solely on the absent doc. It is the unique spoke PORT-FROM that does not resolve to the declared source base. **Fix**: copy the doc into `analysis/` and repoint the cites, OR re-anchor to the in-corpus coven source (`familiar_identity.rs`) that carries the same model.

#### #11 (MED) — warden-runtime fabricates a "Modal" backend for blink
- **warden-runtime/src/lib.rs:11** correctly cites blink: "3 swappable sandboxes (Docker/Coder/Daytona)".
- **lib.rs:21,30** then contradict it: comment "blink's Daytona/**Modal**" + enum variant `Modal, // serverless container sandbox`.
- **analysis/coder/blink.md:18,29,36,65,77**: enumerates exactly three — Docker, Coder, Daytona; grep "Modal" = 0 hits; blink's repo compute dir contains no modal.
- **PARTIAL note**: the candidate also claimed `Cargo.toml:23,44` lists a `local/docker/coder/daytona/modal` feature — that Cargo.toml is only 12 lines and has no such list; that half of the citation is itself wrong. The defect lives solely in lib.rs:21,30. **Fix**: delete the `Modal` variant and change the line-21 comment to "…CoderWorkspace + blink's Daytona." matching line 11.

#### #13 (MED) — the sole warden→halcynoia link points the wrong way
- **ROADMAP.md** L39 (§Z): "the halcynoia seam — a spoke *could* stream substrate events over MoQ" — hypothetical, warden as an event *producer* emitting its OWN substrate events, parked at the end of Integration.
- **halcynoia/CONCEPT.md** L36-37,40 / **README** L9: warden appears only as a `warden-policy`-style *analogy* and a possible future shared `moq-transport` crate; "Not a warden spoke today."
- **Conflict**: for "final target" to hold, warden's roadmap would need to converge ON halcynoia; instead it (a) is hypothetical, (b) is directionally reversed, and (c) trails all other work. The projects share *discipline* (hub-and-spoke) and a hypothetical crate, not a target relationship. **Fix**: describe as two independent hub-and-spoke repos whose only plausible convergence is a hypothetical shared `moq-transport` crate "down the line."

### 4. Clean bill — checked and found CONSISTENT / SOUND

- **Spoke roster completeness**: all 16 crates named in the docs exist under `spokes/` (verified directory listing) and are all Cargo workspace members. No phantom or missing spokes.
- **Materialization depth (disk truth)**: every spoke — including the `[· roster]`-labeled ones — has a real `lib.rs` with traits/types + PORT-FROM comments + `todo!()` bodies; `cargo check --workspace` passes (HANDOFF L21/L32). The *count labels* drift (finding #7) but the underlying materialization is uniform and real.
- **Star-topology dependency graph (code)**: `warden-core` has an empty `[dependencies]`; every other spoke declares `warden-core.workspace = true`. The Cargo graph is internally sound (core = depless root; no self-dep; no spoke-to-spoke deps found). The defect is prose wording only (finding #14), not the build.
- **PORT-FROM citation resolution (the majority)**: every spoke cite other than the three flagged resolves to a real source — `analysis/omnigent.md`, `analysis/coder-org-collection.md`, `analysis/windmill.md`, `analysis/9router.md`, `analysis/coven-cave.md`, `analysis/omnigent-vs-opencoven-10item.md` all exist, as do `repos/omnigent/.../{passwords,oidc,auth}.py` and `repos/coven/.../{familiar_identity,harness}.rs`. Citation lineage is broadly sound.
- **blink 3-backend fact (ground truth side)**: analysis/coder/blink.md consistently reports Docker/Coder/Daytona across five locations; the ground-truth teardown itself is internally consistent — the fabrication is confined to warden-runtime's port (finding #11).
- **9router security assessment (ground truth side)**: ADVERSARIAL-TEARDOWN §T, 9router.md, and warden-gateway/lib.rs all agree 9router = DO-NOT-STEAL / cloaking = "the sin" / gateway anchor = aibridge. The teardown and warden's spoke sourcing cohere; only the memory winner-list entry is uncaveated (finding #9).
- **halcynoia's self-description**: CONCEPT.md and README.md consistently and repeatedly declare halcynoia separate/not-a-spoke — internally sound; the inconsistency is only against the external "final target" premise, which no doc supports.
- **Tiers 0-2 stability**: CORE, GOVERNANCE, CONTAINMENT carry the same number and name in both governing docs; the schism only begins at tier 3. Everything below tier 3 is citable by tier number without ambiguity.

### 5. To-reconcile checklist (priority order)

1. **Adopt one canonical tier taxonomy** (ARCHITECTURE.md's 7-tier 0-6 scheme) and renumber Cargo.toml's member-comment tier headers crate-for-crate. *(fixes #2, #5, #6, and the doc side of #1)*
2. **Fix `warden-spend`'s own header**: change `spokes/warden-spend/src/lib.rs:2` "Tier-2 containment" to the canonical WORK tier, so the crate no longer contradicts both governing docs. *(finishes #1)*
3. **Reframe the halcynoia premise everywhere**: it is an adjacent, separate, out-of-workspace repo linked only by a speculative future `moq-transport` seam; warden's final target = an end-to-end warded turn (HANDOFF §6/§8, ROADMAP §Z). If halcynoia is meant to be a northstar, add that statement to the memory record. **[OWNER DECISION — see #3 above]** *(fixes #3, #4, #13)*
4. **Sync the stub count**: update README.md L13/L20 and ARCHITECTURE.md's `[✓ stub]`/`[· roster]` tags to disk reality (all 16 stubbed); state the count once, consistently with ROADMAP/HANDOFF. *(fixes #7, #12)*
5. **Reconcile the hub/spoke count**: reword HANDOFF L21 to "15 spokes + 1 hub (16 crates)" and L32 "all 16 spokes"→"all 16 crates". *(fixes #8)*
6. **Repair the `warden-identity` cite**: copy `world-identity-plan.md` into `analysis/` (and repoint the lib.rs cites) OR re-anchor to the in-corpus coven `familiar_identity.rs`. *(fixes #10)*
7. **Remove the fabricated Modal backend**: delete the `Modal` variant (warden-runtime/lib.rs:30) and fix the line-21 comment to match the 3-backend ground truth. *(fixes #11)*
8. **Caveat the memory winner-list**: edit memory L18 "routing→9router" to flag DO-NOT-STEAL (cloaking) and note the gateway/credential seat winner = aibridge. *(fixes #9)*
9. **Fix the star-topology prose**: HANDOFF L22 → "every *other* spoke depends on warden-core only (core = depless shared root)". *(fixes #14)*
10. **De-collide the "Governance"/"deep anchor #1" label**: rename ROADMAP phase B or drop the duplicated tag so tier ≠ phase confusion is removed. *(fixes #15)*
