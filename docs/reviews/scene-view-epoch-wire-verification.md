# DG-SV adapter epoch/wire falsification — HOST-only static review

OCP: `DIALECTIC-GRID-DG-SCENE-ADAPTER-EPOCH-WIRE-FALSIFICATION-202611-20261120-86B03E`  
Subidentity: `DG-SV-ADAPTER-FU-A-20261120-198CA1`  
Parent: `DIALECTIC-GRID-DG-SV-FU-ADAPTER-SEAM-20261120-792945-C-20261120-198CA1`  
2026-11-20. Original sources and Git state read-only. This document is the sole owned repository output.

## Verdict / evidence classification

**Candidate is not sufficient as a versioned interop wire contract.** Its schema has no producer epoch, no JSON-safe canonical u64 representation, no enforceable tick adjacency (prose is internally contradictory), and no typed completeness invariant for rules-only revisions. These are **static contract findings**, not observed production defects: no production scene serializer/adapter exists in these sources.

Source locations below use the exact branch `agent/dg-scene-view-oracle-20261120`, abbreviated **C**, and the exact branch file `tests/scene_view_contract.rs`, abbreviated **T**. `C:3,7-9` explicitly disclaims any production export or wire serializer; `C:13,26-30` specifies unsigned numbers, world/rules revisions and presentation tick; `C:34-36` is the disputed delta definition. The preceding hypothesis is `docs/reviews/scene-view-adapter-seam-followup.md:10-16,20-50,65-86`.

The exact Arcade Runtime entrypoint declarations at `/home/user/code/arcade-runtime/src/sprites.d.ts:1-67` expose sprite types/draw helpers, while `/home/user/code/arcade-runtime/src/ui.d.ts:1-47` exposes Canvas UI/focus/notice helpers. Neither is a Dialectic Grid scene transport or decoder. This is an absence-of-declaration observation, **not** an assertion about runtime internals.

### Independently falsified claims

1. **Epoch/replay:** `C:15-28,34` contains `schema`, revisions and tick but no epoch/incarnation discriminator. `T:39-47` stores only `world,rules,tick`; `T:221-230` compares only the revision triple. Consequently a restarted producer reusing the same triple can present a new delta indistinguishable from a valid old delta. A stale pre-restart message can likewise apply to a new incarnation when triple and before-material happen to coincide. A unique epoch is necessary; a monotone local tick alone cannot solve restart ABA.
2. **u64 string canonicality:** `T:60-64` uses Rust `parse::<u64>()` and accepts lexical variants such as `+12` and `012` (and possibly surrounding policy is only `split_whitespace`, `T:87-102`). `C:13` says “canonical ASCII bytes” but does not define JSON field types or a decimal regex. A JSON number for `9007199254740993` cannot round-trip as an exact JS Number; there is no candidate requirement that all revisions/ticks be canonical decimal **strings**. This does not claim Rust parsing suffers JS precision loss.
3. **Tick continuity:** `C:34` requires `next > base`, but `C:36` says gaps must resync. The oracle actually enforces `tick == bt.checked_add(1)` at `T:224-230`. `fixtures/scene-view-v1/missing-delta.scene:3-6` rejects 12→15. The document fails to say whether 12→14 is a valid coalesced producer delta or a missing event; the executable oracle chooses strict adjacency.
4. **MAX/overflow:** `T:225` correctly uses `checked_add(1)` for tick. `T:227` uses `bw.saturating_add(1)`: at `world=u64::MAX`, a nonempty changed-cell list with unchanged world revision is rejected by `T:252-254`; however the contract must explicitly forbid world edits at MAX and require a new version domain or reset protocol, not silently wrap/restart in same epoch.
5. **Rules-only revision:** `C:27,34` permits rules to increase independently, and `T:228,255-259` installs any nondecreasing rules number without requiring a rules-dependent projection payload. `T:39-47` contains no rules projection; `T:214-259` ignores every other delta key not selected by its parser. Thus a rules-only `r1→r2` and zero cells is accepted by the oracle despite no means to show that permissions/status/labels reflect r2. A revision counter is not a complete projection.
6. **Fixture coverage:** `T:6-36` lists only eight fixed fixtures. `T:269-291` checks accept/reject and deterministic repeated parsing; `T:314-344` checks some transactional errors and one edit. There is no direct test for epoch restart ABA, canonical JSON/string decimals, u64 MAX, duplicate replay *after* install, or rules-only completeness. `T:232-259` stages changes transactionally, but acceptance of unrecognized keys and absent epoch are untested.

## Explicit input → required expected result matrix

Notation: `S(E,t,w,r,P)` = installed coherent snapshot, producer epoch E, decimal-string u64 tick/world/rules; P is complete rules-dependent projection with `projection_rules_revision=r`. `D(E,bt→nt,bw→nw,br→nr,cells,P?)` is a delta. “resync” means reject without changing installed scene/tick, request new coherent snapshot; “ignore” means no install/no side effects. Every row below is a **proposed wire acceptance case**, unless annotated with actual oracle coverage; there is no executed JSON adapter.

| # | Input / prior state | Expected wire result | Current fixture oracle / discrepancy |
|---|---|---|---|
| 01 | No scene → `S(A,"12","2","1",P1)` | install atomically | Snapshot parsing only; no epoch or P |
| 02 | S(A,12,2,1,P1) → D(A,12→13,2→3,1→1, two valid sorted cells) | install once | Accepted `edit.scene:1-7`, `T:333-342` |
| 03 | S(A,12,2,1,P1) → D(A,12→14,2→3,1→1, valid cell) | resync (tick gap) | `T:225` rejects; `C:34` strict-greater alone admits |
| 04 | S(A,12,2,1,P1) → D(A,12→13,...), then duplicate same D(A,12→13,...) | first install, second ignore as duplicate; never reapply | second base mismatch at `T:224`; no explicit duplicate policy |
| 05 | S(A,12,2,1,P1) → D(A,11→12,1→2,1→1, cells) | resync/ignore stale rewind, no change | base check rejects (`T:224`) |
| 06 | S(A,12,2,1,P1) → D(B,12→13,2→3,1→1, cells) | reject wrong epoch; resync until B snapshot | candidate/oracle have no epoch |
| 07 | S(A,12,2,1,P1) → S(B,0,0,0,P0), then late D(A,0→1,0→0,0→0,[]) | B snapshot replaces generation; late A ignored | cannot distinguish A/B |
| 08 | S(A,MAX,2,1,P1) → D(A,MAX→0,2→2,1→1,[]) | reject overflow, require new epoch + snapshot | `T:225` checked overflow correctly |
| 09 | S(A,MAX,2,1,P1) → D(A,MAX→MAX,2→2,1→1,[]) | reject non-increment/replay | `T:225` rejects |
| 10 | S(A,12,MAX,1,P1) → D(A,12→13,MAX→0,1→1,cell) | reject world rewind/overflow | `T:226` rejects |
| 11 | S(A,12,MAX,1,P1) → D(A,12→13,MAX→MAX,1→1,cell) | reject nonempty edit without +1 revision | `T:252` rejects; saturating bound ambiguous |
| 12 | S(A,12,2,MAX,Pmax) → D(A,12→13,2→2,MAX→0,[],P0) | reject rules rewind/overflow; epoch change needed | `T:228` rejects |
| 13 | S(A,12,2,1,P1) → D(A,12→13,2→2,1→2,[],**no P2**) | resync: rules-only update incomplete | **oracle accepts** (`T:223-259`) |
| 14 | S(A,12,2,1,P1) → D(A,12→13,2→2,1→2,[],complete P2) | install atomically; P2 revision must be 2 | oracle accepts but never verifies P2 |
| 15 | S(A,12,2,1,P1) → D(A,12→13,2→2,1→2,[],P2 tagged r1) | resync, mismatched rules projection | oracle accepts by ignoring P2 |
| 16 | S(A,12,2,1,P1) → D(A,12→13,2→2,1→1,[],no P) | install presentation-only no-op | oracle accepts (`T:252-259`) |
| 17 | S(A,12,2,1,P1) → D(A,12→13,2→3,1→1,[]), no cells | reject; scene unchanged | `T:252-254` rejects |
| 18 | S(A,12,2,1,P1) → D(A,12→13,2→2,1→1,[wrong before]) | reject transaction/no partial install | `T:244-258` rejects |
| 19 | Incoming JSON `render_tick:9007199254740993` numeric | reject non-string field, no Number coercion | no JSON codec |
| 20 | Incoming `render_tick:"9007199254740993"` | accept exact decimal if other fields valid | no JSON codec |
| 21 | Incoming `render_tick:"018"`, `"+18"`, `" 18"`, `"-1"`, `"18446744073709551616"` | reject all noncanonical/out-of-range strings | `T:60-64` does not enforce canonical lexical grammar |
| 22 | Snapshot A/t12 and delta A 12→13 with unchanged w2 but changed cells | reject mismatched world revision | `T:252-254` rejects |
| 23 | Snapshot A/t12/w2/r2 and D(A,12→13,2→2,2→1,[]) | reject rules rewind | `T:228` rejects |
| 24 | Snapshot B/t0 after coherent A/tMAX → late A/tMAX snapshot | ignore stale epoch A, no overwrite | no epoch or snapshot freshness rule |

`MAX=18446744073709551615`. A complete rules projection must be authoritatively defined; its shape is **not inferable** from sprite/UI declarations. Numeric examples are logical wire designs, not fixture files executed against the Rust test.

## Minimal proposed schema diff (design only, **not applied**)

```diff
 scene-view-v1 snapshot:
+ epoch: OpaqueEpochString          # unique on producer incarnation/restart; bounded, never reused
- render_tick: unsigned integer
- world_revision: unsigned integer
- rules_revision: unsigned integer
+ render_tick: CanonicalU64String   # ^(0|[1-9][0-9]*)$, BigInt range 0..2^64-1
+ world_revision: CanonicalU64String
+ rules_revision: CanonicalU64String
+ rules_projection: RulesProjection # complete, tagged rules_revision, typed version/schema
 scene-view-v1 delta:
+ epoch: OpaqueEpochString
- base_render_tick: unsigned integer
- render_tick: unsigned integer
+ base_render_tick: CanonicalU64String
+ render_tick: CanonicalU64String   # next == checked(base + 1); no coalescing in v1
+ base_world_revision/world_revision: CanonicalU64String
+ base_rules_revision/rules_revision: CanonicalU64String
+ rules_projection?: RulesProjection # REQUIRED iff rules_revision != base_rules_revision
+ # If projection cannot be supplied, emit a coherent full snapshot instead.
+ # All three base revisions AND epoch must match installed scene.
+ # Every changed field is validated and installed in one transaction.
+ # Snapshot acquisition on any gap/epoch mismatch; reject old-epoch late work.
```

If `RulesProjection` cannot yet be specified without involving gameplay semantics, the strictly smaller safe rule is **reject any rules_revision change in delta and require a coherent snapshot**. This avoids implying that the existing fixtures establish status completeness. Explicitly choose whether the message is a logical (potentially >32 KiB) representation or an encoded bounded wire frame; `C:30` caps a frame at 32 KiB but the candidate currently supplies no serializer or actual byte-size oracle.

## Reproducible HOST-only evidence and observed outputs

All commands below are observational; none uses browser, GPU, npm, network Git, devices, or production source edits. Executed through the authenticated project workspace.

```sh
git status --short --branch
# observed before this report: ## main...origin/main [ahead 4]
# ?? agent-prompts/  ?? bridge.yml  ?? docs/release-review/  ?? docs/reviews/  ?? prompts/
git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md | nl -ba
# observed: lines 34-36 state strict-greater, gap-resync; no epoch field in schema
git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs | nl -ba
# observed: T:39-47 u64 triple; T:60-64 parse::<u64>; T:224-230 exact base/checked +1
# observed: T:252-259 edit-count guard and transactional commit
git show agent/dg-scene-view-oracle-20261120:fixtures/scene-view-v1/missing-delta.scene
# observed: base 12 2 1 / revisions 3 1 15 / expect reject
git show agent/dg-scene-view-oracle-20261120:fixtures/scene-view-v1/edit.scene
# observed: base 12 2 1 / revisions 3 1 13 / two changes / expect accept
nl -ba /home/user/code/arcade-runtime/src/sprites.d.ts
# observed: 67 lines of sprite type/function reexports; no scene epoch or ingestion API
nl -ba /home/user/code/arcade-runtime/src/ui.d.ts
# observed: 47 lines of UI reexports; no scene epoch or ingestion API
```

A supplementary `rg` invocation with an invalid regex returned exit 2 ("unclosed character class"); **it is not test evidence**. No `cargo test` was run because the candidate lives on a separate Git ref and checkout/worktree mutation is forbidden here. The test matrix is therefore *proposed*, while its Rust parser predictions are derived from cited branches, not claimed observed test executions.

## Three disjoint canonical OCP follow-ups (fully executable briefs, no duplicate source ownership)

### FU-EPOCH-ABA — independent incarnation/replay proof
Identity: `DG-SV-EPOCH-ABA-FALSIFY-20261120-A`. HOST only, strictly read-only original repository. Own only `docs/reviews/scene-view-epoch-aba-falsification.md`. Compare C:26-36 and T:39-47,214-259; construct a pure input→expected sequence matrix (≥12 cases) spanning restart ABA, delayed snapshots, epochs A/B reuse of numeric triples, valid cross-epoch reset and stale deltas. Check whether any existing test distinguishes epoch via `git show`, quote file:line evidence. No browser/GPU/npm/network Git/deploy/device/source or Git mutation. Deliver own SHA/diff and final OCP agent_checkpoint; explicitly list unimplemented serializer tests.

### FU-U64-WIRE — canonical decimal boundary proof
Identity: `DG-SV-U64-DECIMAL-WIRE-FALSIFY-20261120-B`. HOST only, original source read-only. Own only `docs/reviews/scene-view-u64-wire-falsification.md`. Compare C:13,26-36 and T:60-64,221-230. Construct ≥16 input→expected cases for zero, leading zeros, sign, whitespace, 2^53±1, MAX, MAX+1, primitive JSON numeric vs string, tick/rules/world overflow. Static host-only checks and observed output; minimal decoder schema sketch, no production edit. SHA/diff + OCP checkpoint.

### FU-RULES-CONTINUITY — rules-projection/sequence contract
Identity: `DG-SV-RULES-CONTINUITY-FALSIFY-20261120-C`. HOST only, original source read-only. Own only `docs/reviews/scene-view-rules-continuity-falsification.md`. Compare C:26-36 and T:214-259,269-344, fixtures edit/missing-delta. Construct ≥16 cases of +1, gap, duplicate, world/rules independent increments, rules-only delta with absent/stale/complete rules projection, MAX and atomic rollback. Report exact mismatch of documented vs fixture acceptance; minimal schema alternatives and reproducible static checks. SHA/diff + OCP checkpoint.

### Recursive delegation contract for each follow-up — exact required copy

MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
/home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
/home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
legacy queue files. When you identify a substantial independent operation field that
cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
child to propagate it unchanged to its children. Retain integration responsibility:
worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
and record durable checkpoints. No child may exceed the hardware safety boundaries
above. Use operator skill yourself even if workers are not needed, for task/checkpoint
evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
