# R4 resync reentrancy and single-flight oracle (static specification)

OCP: `DIALECTIC-GRID-20261121-R4-RESYNC-REENTRANCY-20261121-6AA96D`. Follow-up `DG-SV-R4-RESYNC-REENTRANT-FU-20261121-E`; parent `DIALECTIC-GRID-R4-EPOCH-PROJECTION-20261121-20261121-D373F6`. Baseline `25b4265`; comparison branch `agent/dg-scene-view-oracle-20261120`.

## Verdict and source evidence

**STATIC SPECIFICATION; NOT A RUNTIME PASS.** Comparison contract `docs/architecture/scene-view-v1-contract.md:1-9,40-44,53` explicitly calls this a proposed fixture oracle without production export, wire adapter, or browser consumer. Its `:28,34` require producer-local presentation ticks and strictly `tick > base`; `:36` additionally demands a coherent snapshot for gaps. The actual comparison fixture `tests/scene_view_contract.rs:221-230` requires **exact +1** with checked overflow, unchanged base tick/world/rules, nonrewinding revisions. It clones and transactionally installs on success at `:232-259`, with local fixture and atomic-failure coverage at `:269-289,315-344`. `fixtures/scene-view-v1/missing-delta.scene:1-6` rejects 12→15; its declared `revisions 3 1 15` is not a 12→14 test. Parent `docs/reviews/scene-view-r4-epoch-projection-fu-20261121.md` supplies the epoch continuity model; `docs/reviews/scene-view-r4-asset-projection-fu.md:18-24,34-42,49` specifies projection/RAF fences but does not execute them. Neither fixture proves reentrant request, DOM, epoch authentication or lifecycle.

Adopt **contiguous +1** as the conservative harness policy. Strict-greater alone cannot establish complete cumulative delta semantics. Reject 12→14/15 without interpolation, partial apply, or inferred tick. A producer-defined cumulative envelope would require a separate explicit completeness proof.

## Formal state machine and atomic invariants

State `S=(g,s,e,phase,q,P,requestCount,events,resources)`, where `g` is mount generation, `s` subscription identity, `e` independently authenticated producer epoch, `phase∈{Live,AwaitSnapshot,Unmounted}`, `q` unique pending request token or null, and immutable `P=(canonicalSceneBytes,semanticDOMBytes,t,w,r,overlayBytes)`. Let `H(P)` be a collision-resistant digest over length-prefixed scene, DOM and overlay bytes plus (e,t,w,r); preserve literal frozen bytes as the strongest assertion rather than relying solely on digest equality. Initial `S0=(g1,s1,A,Live,∅,P12,0,…)`, `P12=(scene12,DOM12,t12,w2,r1,overlay12)`.

1. `Delta(g',s',e',base,t,...)`: reject without side effects if g/s/e mismatches, unmounted or AwaitSnapshot. In Live, validate full base tuple, `t=checked_add(base,1)`, all sorted unique changes and before-values, world/rules/overlay/DOM coherence; commit a freshly frozen complete P **once** only after validation. On discontinuity, retain exact P, atomically assign fresh q and AwaitSnapshot **before** invoking possibly synchronous `requestSnapshot(q,g,s,e)`.
2. `Gap` while AwaitSnapshot: no second request; reject all delta events, *including* valid-looking 12→13. Every callback checks g/s/e and phase before effect.
3. `Snapshot(g',s',e',q',bytes)`: accept only matching authenticated g/s/e/q and fully validated coherent scene + semantic DOM + overlays. Install all fields in one commit and clear exactly q. Wrong token, malformed payload, stale epoch or revision rewind retains P and q; an invalid snapshot cannot accidentally unlock delta intake.
4. `requestSnapshot` synchronous throw: q and AwaitSnapshot remain installed with explicitly recorded transport failure; no implicit recursive retry, rollback-to-Live or fabricated tick. Retry requires a separate bounded policy/event with a fresh token that invalidates its predecessor; if request callback delivered matching snapshot **before throwing**, success remains committed and throw cannot undo it.
5. `Unmount`: increment/invalidate g and clear owned callbacks **before** unsubscribe which may synchronously reenter; stale events must be inert. Only independent authenticated lineage can start epoch B (including B:t0).
6. `RAF/resize/context/asset`: may update disposable graphics resources but never P/DOM/t/w/r. A staged asynchronous validator rechecks g,s,e,q and P identity immediately before commit.
7. **Single flight**: at most one current q and no more than one request per uninterrupted pending interval. A callback carrying a prior q cannot clear newer pending q. No authority calls ever.

Model `requestSnapshot` as a controllable synchronous callback that can enqueue, deliver nested callbacks, throw, or return. Scheduler: FIFO by (virtualTime,insertionIndex), enumerate pairwise reverse order for same-time ties; force-deliver canceled callbacks; cap at **1000 delivered events** per schedule, abort/fail if exceeded (not a passing truncation). Hash P/DOM at every event boundary and log requests, token writes, installs, RAF/DOM commits, cancellations and authority calls.

## Deterministic schedules (not executed)

Notation `I12`=exact frozen P12/DOM12/overlay12, `I13`=fully validated new tuple (A,13,3,1) and bytes, `I20`=(A,20,appropriate coherent world/rules), `B0`=authenticated epoch-B snapshot. `Z`=no scene/DOM installs or authority effects and identical H(P), q, phase, resources and counters (except explicitly identified input-event accounting). Every negative event asserts literal P bytes equal to prior frozen version, not merely same revisions.

| ID | Schedule (initial A12 unless stated) | Expected assertions |
|---|---|---|
| R01 positive | valid A:12→13 (two sorted before-correct cells); then unrelated RAF | commit exactly I13 once, DOM13 coherent; requestCount=0, authority=0; RAF preserves H(I13) |
| R02 gap14 | A:12→14; duplicate A:12→14 | I12 unchanged; q1 installed before request; phase AwaitSnapshot, requestCount=1 |
| R03 gap15 | A:12→15 carrying superficially valid edit; nested A:12→14 | I12 literal scene/DOM unchanged, no partial cells; requestCount=1 |
| R04 nested contiguous | A:12→14; requestSnapshot synchronously delivers A:12→13, then returns | pending preexists; nested valid delta rejected; I12 retained, one request; phase pending |
| R05 malformed nested | gap14; request invokes malformed snapshot(q1), wrong-token snapshot(qX), repeated gap15 | no unlock; I12 and q1 retained, count=1; no DOM or overlay drift |
| R06 synchronous resolution | gap14; request synchronously delivers coherent A:t20(q1), then returns; delayed A:12→13 | I20 installed once, q cleared; old delta cannot overwrite I20 (may request a *new* snapshot under conservative stale policy—record exact policy, do not assert Z for request count) |
| R07 request throw | gap15; request throws before callback; deliver duplicate gap | I12, q1, AwaitSnapshot preserved; transport error recorded; one request, no recursive spin |
| R08 resolve then throw | gap14; request synchronously installs coherent A:t20(q1), then throws | I20 remains committed and Live; exception cannot roll back or re-request; error telemetry cannot mutate P |
| R09 racing tokens | q1 pending; explicit bounded retry assigns q2; late coherent q1 snapshot; q2 malformed; q2 coherent A20 | q1 inert, malformed q2 retains pending, only valid q2 commits I20 |
| R10 snapshot/old delta tie | q1 pending; A20(q1) and A:12→13 tied at same time, run both orderings | outcome scene is I20 both orders; exact request count after late stale delta depends declared post-resync policy; no I13 install |
| R11 remount/ABA | gap; unmount g1 with reentrant unsubscribe A event; authenticate g2/s2/B0; force A20(q1) and A13 | B0 exact bytes survive, zero stale source/DOM/authority commits; no borrowed callback resurrects g1 |
| R12 overlay fault | A12→13 with rules r2 but incomplete overlay/DOM; then coherent q1 snapshot A20/r2 | reject mixed scene13/DOM12; only coherent full P20/r2 ever installed |
| R13 overflow | installed A:u64::MAX; same-tick delta, overflow/wrap-to-zero delta, request throw | no panic/wrap, unchanged frozen P; fail-safe pending policy and bounded request count |
| R14 async validation tie | begin staging A13, gap→coherent A20, resume old A13 validation; reverse completion order | commit fencing guarantees no stale overwrite; final I20 for both orders |
| R15 context tie | loss, gap, restore, canceled RAF forced, matching A20 snapshot, RAF; reverse tied RAF/snapshot | no renderer-generated tick; any drawn P is whole I12 or I20 per declared stale-frame policy, never hybrid |

For each schedule also run negative mutations: wrong g/s/e, mismatched base world/rules, duplicate/unsorted cells, invalid material, q from prior mount, duplicate snapshot, DOM serialization exception, double unmount and bogus authenticated-epoch marker. Positive controls: valid A12→13, matching full A20, and authenticated B0→1. Assert pairwise tie permutations preserve the expected terminal immutable P, not necessarily telemetry order.

## Throwing authority spy

Replace all game-command dispatch, movement/collision authority, `World` mutation/edit/revision methods, governance voting/rules/federation mutation, and `ExplorationState::tick` with spies that increment `authorityCalls` **then throw**. Before and after every event compare frozen authoritative game/world/governance/exploration byte digests. Require `authorityCalls==0` even when renderer fails. This is a future harness requirement, **not exercised by** test-only `Scene` (`tests/scene_view_contract.rs:203-211`).

## Verification, ownership and follow-ups

Read-only verification commands: `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`, `git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs`, `git show agent/dg-scene-view-oracle-20261120:fixtures/scene-view-v1/missing-delta.scene`, and `git status --short --branch`. The current checkout lacks the candidate contract/test (comparison branch only). No browser/GPU/npm/network Git/hardware/deploy or runtime test performed. Only this review document is owned; leave other untracked review/prompt files untouched.

Independent open work (distinct narrower OCP fields): (1) executable synchronous reentrancy and throw scheduler, (2) token ABA, remount and late-callback fencing, (3) immutable scene/DOM overlay and throwing-authority spy integration. Each should own unique test/review files and prove actual execution before any runtime PASS claim. The requested dispatch campaign requires separate prompt ownership or operator catalog authorization because this worker's file ownership is restricted to this review; do not forge dispatch receipts.
