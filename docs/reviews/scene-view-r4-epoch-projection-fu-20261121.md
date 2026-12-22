# R4 epoch/delta/snapshot continuity falsification

OCP: `DIALECTIC-GRID-R4-EPOCH-PROJECTION-20261121-20261121-D373F6`; unique follow-up `DG-SV-R4-EPOCH-PROJECTION-FU-20261121-C`. Parent OCP `DIALECTIC-GRID-DG-SV-RESTORE-R4-ASSET-PROJECTION-20261120-20261120-6CD081`. Baseline `25b4265`, read-only candidate `agent/dg-scene-view-oracle-20261120`.

## Verdict — STATIC ONLY, runtime unproven

The candidate is expressly a proposed fixture oracle, not a production Rust export, wire protocol or browser adapter (`git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md:1-9,40-44,53`). Its contract `:28,34` requires a producer-local monotone presentation tick and says `tick > base`, but `:36` requires snapshot on missing ticks. Its `tests/scene_view_contract.rs:221-230` instead implements exact `tick == base.checked_add(1)`. The fixture `fixtures/scene-view-v1/missing-delta.scene:1-6` rejects 12→15. `tests/scene_view_contract.rs:232-259` stages a clone and commits after validation; `:269-289,315-344` cover local deterministic fixtures/atomic errors and a positive 12→13, not async lifecycle. Parent `docs/reviews/scene-view-r4-asset-projection-fu.md` and `docs/reviews/scene-view-authority-epoch-fu.md` both leave actual adapter continuity open.

**Provisional safe interpretation:** exact contiguous +1 with checked u64 arithmetic, otherwise one coherent authenticated snapshot. A strict-greater cumulative delta would need its own documented complete-range semantics and tests. A context restore/RAF is never a source tick.

Required state `(mountGeneration g,subscription s,authenticatedEpoch e,phase,pendingRequestId q,P)`; immutable `P=(sceneBytes,semanticDOMBytes,tick,worldRevision,rulesRevision,fullOverlays)`. Reject wrong g/s/e/q before effects. A genuine gap marks AwaitSnapshot and records q **before** calling possibly reentrant `requestSnapshot`. Reject all deltas pending, including late contiguous ones. Malformed/wrong-token snapshots retain pending; matching coherent snapshot atomically replaces entire P and clears only its q. A new epoch requires independently authenticated lineage, never guessed from tick 0. Unmount invalidates g before unsubscribe reentry. During pending choose a declared stale-frame policy; never present partial t14. Rules-derived overlays and semantic DOM must change atomically with rules revision. Graphics callbacks leave P bytes and revisions unchanged.

## Deterministic event schedules — specifications, NOT executed

Initial g1/s1/A:t12,w2,r1 with frozen scene12 and DOM12; use ≤1000 fake scheduler events, reverse equal-time ties, force canceled closures, assert per-step exact bytes/phase/request count/authority calls.

| Case | Event order | Required result |
|---|---|---|
| E01 | Valid A 12→13 edit, duplicate 12→13 | Commit P13 once; duplicate inert |
| E02 | A 12→14 empty delta | Gap rejected; P12 bytes unchanged; one qA |
| E03 | A 12→15 valid-looking changes | Reject before staged cells/DOM; one qA |
| E04 | Gap 12→14; gap 12→15; delayed 12→13 | AwaitSnapshot stays; no extra requests/install |
| E05 | Gap triggers synchronous requestSnapshot delivering nested 12→13, malformed snapshot, repeat gap | q set before call; exactly one request, no partial state |
| E06 | Pending q1; wrong-q A snapshot20; matching-q coherent A snapshot20 | Only matching snapshot commits P20 atomically |
| E07 | A snapshot20 then force old A base12→13/14/15 | No changes to P20, DOM20, phase or RAF |
| E08 | Queue A callback; g1 unmount with synchronous unsubscribe callback; g2/s2 authentic B:t0; force old A | Old callback zero effects; B0 preserved |
| E09 | B0; spoof A20 on s2; spoof B0 on s1; valid B0→1 | Only authentic B1 installed |
| E10 | A:tMAX; MAX→0 and MAX→MAX; requestSnapshot throws | No wrap/panic; pending/failure explicit; no unbounded retry |
| E11 | A 12→13 rules r1→r2 with omitted/stale overlay; coherent snapshot r2 | Reject incomplete overlay or demand complete replacement; never mix scene r2/DOM r1 |
| E12 | Begin async A13 validation; install A20 snapshot; resume old validation, reverse tie order | Install identity rechecked; P20/DOM20 untouched, no stale RAF |

Additional negative controls: same numeric tick with different epoch; duplicate snapshot; bad base world/rules; reordered/duplicate cells; invalid material; old request token on new mount; DOM serialization throw; double unmount. Positive controls: A12→13, matching A20 snapshot, B0→1 all accepted exactly once. Reversing gap-vs-snapshot arrival must never produce mixed projections.

## Throwing authority spy / acceptance boundary

Instrument all gameplay commands, movement/collision decisions, `World` edit/revision mutators, governance/federation mutations and `ExplorationState::tick` as throwing spies incrementing `authorityCalls`. For every scheduler event compare immutable game/world/rules/exploration byte hashes before/after; require `authorityCalls=0`, no mutator invocation, and no source tick manufactured by rendering. The test-local `Scene` at `tests/scene_view_contract.rs:203-211` lacks g/s/e/request token/DOM, so this spy specification is not yet executed.

## Checks and open work

Performed host-only `git show` of comparison contract lines 1–53, fixture 1–6, test 190–355; read R4 parent and epoch authority reviews; `git status --short` identified existing unrelated untracked paths, preserved. No browser/GPU/npm/network Git/deploy, no cargo/runtime suite, no production edits. All 12 schedules above remain unexecuted. Needed independent work: (1) epoch handshake/spoof, (2) reentrant snapshot harness, (3) overlay/MAX and authority-spy seam. Dispatch is distinct from verified implementation.
