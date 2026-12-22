# R4 RAF / context-generation cancellation — independent static falsification

- Canonical OCP: `DIALECTIC-GRID-R4-RAF-CONTEXT-20261121-20261121-CB617B`
- Follow-up: `DG-SV-R4-RAF-CONTEXT-FU-20261121-B`
- Parent: `DIALECTIC-GRID-DG-SV-RESTORE-R4-ASSET-PROJECTION-20261120-20261120-6CD081`
- Baseline: `25b4265`; comparison branch (read-only): `agent/dg-scene-view-oracle-20261120`
- Boundary: HOST-only static review. No browser/GPU/npm/network Git/deploy, production edits, or authority invocation.

## Source-qualified outcome

**UNVERIFIED at runtime.** The candidate explicitly identifies itself as a *proposed contract and fixture oracle*, not production export (`git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md:1-9,40-44,53`). Its requirements mention canceling RAF/subscriptions on context loss but provide no scheduling implementation (`:44`). The fixture `apply_delta` is a synchronous cloned-and-commit transaction (`tests/scene_view_contract.rs:214-259`), and its tests cover parsed fixtures and deterministic bytes (`:269-289`), not RAF callbacks. Parent review `docs/reviews/scene-view-r4-asset-projection-fu.md`, especially R4.3/R4.8/R4.9/R4.10, supplies proposed adversarial cases. No observed RAF cancellation pass can be derived from these facts.

## Minimal scheduler contract

Model `G=(mountGeneration,surfaceGeneration,live,contextAlive,currentRAF,projection)`; `currentRAF` is either null or a *unique identity* `(requestId,mountGeneration,surfaceGeneration,projectionIdentity)`. The scheduler retains canceled callbacks in `canceledButDeliverable`; `cancelAnimationFrame` is advisory, not a proof that a callback cannot execute.

1. On S1 loss, **invalidate S1 generation first**, detach `currentRAF=r1` if it points to S1, then request cancellation; all release/abort/dispose calls happen after the fence. Context restoration allocates a distinct S2 generation and installs only a newly scheduled r2.
2. At callback entry, compare **the whole identity** (request id + mount + surface + current projection identity) against the current token, and check live/contextAlive. A mismatch returns with no drawing, no clearing of `currentRAF`, no scheduling, and no projection/DOM/scene/authority side effect. `finally { currentRAF=null }` without token comparison is a bug.
3. Clear the matching token *before* a valid active callback can draw or trigger reentrant work. If a paint requests another frame, it must use the same single-flight arbitration; no two simultaneously current tokens.
4. `abort()` and external disposers can synchronously call back into the adapter or throw. Mark resources detached/released in ownership ledger **before** calling external code; continue releasing independent resources despite a throw. Reentrant loss/unmount cannot revive an old generation.
5. RAF and context events leave immutable projection bytes and `(producerEpoch,renderTick,worldRevision,rulesRevision)` unchanged. An active r2 paints already accepted coherent P; an old r1 never advances source time. Authority mutation spy remains at zero.

## Exact deterministic traces (specifications; NOT executed)

Symbols: `req(r,S)` enqueues; `cancel(r)` marks canceled yet force-deliverable; `fire!(r)` executes even if canceled; `fire(r)` runs active; `P=A:t12/w2/r1`; `effects` includes draw, RAF request/cancel, DOM, scene, allocations and authority. At every step assert `currentRAF ∈ {null,one token}`.

| Trace | Ordered events | Required observations |
|---|---|---|
| T1 stale-before-active | `mount g1/S1/P; req(r1,S1); loss(S1); cancel(r1); restore(S2); req(r2,S2); fire!(r1); fire(r2)` | Before stale delivery: current=r2. Immediately after `fire!(r1)`: **current=r2** and effects unchanged; no r3. After `fire(r2)`: exactly one paint of P on S2, current=null. |
| T2 active-before-stale | same prefix through r2; `fire(r2); fire!(r1)` | Exactly one S2 paint; stale callback cannot clear a newly scheduled r3 if active draw synchronously queues r3. Final state equals T1 modulo deliberate r3 scheduling. |
| T3 stale-clears-current adversary | S2/r2 current; stale r1 executes `finally` | A naïve unconditional null assignment is detected: `currentRAF` MUST still equal r2; `fire(r2)` must remain effective. |
| T4 loss ties callback (two permutations) | (a) `fire(r1); loss(S1)`; (b) `loss(S1); fire!(r1)` | (a) one lawful pre-fence S1 draw possible; (b) zero r1 effects. No equality claim for historical draw counts, but both end with invalid S1 and unchanged P. |
| T5 restore and late loss | `loss(S1); restore(S2); req(r2); nested loss(S1); fire(r2)` | Old S1 event must not invalidate S2; one S2 paint. New loss(S2), in contrast, must fence r2 immediately. |
| T6 reentrant abort | `req(r1,S1); loss(S1): fence→abort(q1)→q1 callback→loss(S1) nested→dispose(d1) throws; restore(S2); req(r2); fire!(r1); fire(r2)` | q1 and r1 produce no S2 writes; d1 attempted once; other owned handles also attempted; nested loss no duplicate release; active r2 paints once. |
| T7 unmount ABA | `g1/S1/r1; unmount(g1); mount(g2/S2); req(r2); fire!(r1); fire(r2)` | r1 cannot clear or draw g2 even if request ids are reused; r2 positive paint exactly once, final projection unchanged. |
| T8 duplicate/forced delivery | `req(r2,S2); fire(r2); fire!(r2)` | second invocation has no token match, thus no second draw or schedule. |
| T9 callback-in-callback | `fire(r2)` draws and synchronously requests r3; external disposer schedules another request | arbitration preserves exactly one current RAF (r3 or explicitly replaced r4), and earlier callback cannot clear newer token. |

For all stale `fire!` calls, assert equality of the *full* pre/post effect log, `currentRAF`, surface identity, producer tuple, canonical projection SHA, and scene/DOM snapshot. Do **not** classify legitimate cleanup from loss as a stale-callback effect. Positive control T1/T2 is mandatory: a harness that suppresses every callback fails.

## Proposed host-only fake-scheduler assertions

- Keep `callbacks: Map<id,closure>` after cancellation; `fireForced(id)` removes only scheduler bookkeeping, invokes the closure exactly once and records entry even if marked canceled.
- Verify requestId ABA separately from mount/surface generation ABA; stale callbacks must check all fields.
- At each event boundary assert current pending count ≤1, drawing only when live and token exact, zero game/world/governance mutation calls, and unchanged bytes/tick for every graphics event.
- Inject synchronous abort callback, recursively invoked loss, disposer throw, and an active r2 callback that re-requests r3. Capture order-specific expected effects, not just aggregate equality.
- Test both orders of each tied pair `loss↔r1`, `restore↔stale completion`, `r1↔r2`, and `unmount↔r2`; seed exhaustive bounded permutations deterministically and report first minimal counterexample.

## Three independent, narrowly scoped follow-up prompts (prepared, not dispatch receipts)

**FU-RAF-TOKEN-ABA** — Unique `DG-SV-R4-RAF-TOKEN-ABA-FU-20261121-CB617B-A`. Own a new dedicated host-only test fixture/report path (coordinate claim first). Implement fake RAF that forcibly invokes canceled r1 after S1 loss/S2 restoration with r2 current; reverse r1/r2, force double delivery, reuse numeric request ids across g1/g2. Prove token identity and active-r2 positive control, report event logs and minimal counterexample. No source edits or browser/GPU/npm/network/deploy.

**FU-RAF-REENTRANT** — Unique `DG-SV-R4-RAF-REENTRANT-FU-20261121-CB617B-B`. Own separate host-only test fixture/report. Simulate invalidate-before-abort, synchronous decode completion/loss recursion, disposer throw and release ledger. Assert all owned resources attempted once, no S1 writes on S2, no lost current r2, no stale callbacks scheduling RAF. Include negative mutant that invalidates only after abort. No production edit or device/runtime launch.

**FU-RAF-PROJECTION-FENCE** — Unique `DG-SV-R4-RAF-PROJECTION-FENCE-FU-20261121-CB617B-C`. Own separate host-only fixture/report. Interleave snapshot tick A:12, r1(S1), loss/restore, accepted coherent A:20, stale r1, active r2; verify immutable byte/tick fence, surface-generation identity, no scene tick manufactured by RAF, DOM/scene hash consistency, authority spy zero. Include wrong-projection token and active r2 controls. No production edit/browser/GPU/npm/network/deploy.

Every child prompt must carry the **entire mandatory recursive delegation contract and special campaign rule verbatim from its parent**, keep distinct paths, report exact checks and a canonical checkpoint. Child dispatch is contingent on operator ownership/capacity and must never duplicate existing work; receipt is not result.

## Classification / open questions

**STATIC REVIEW COMPLETE; RUNTIME RAF/CONTEXT CLAIM UNKNOWN.** Missing executable adapter and fake scheduler prevent a pass claim. Open: implement isolated fixture(s), observe forced delivery, prove current-token non-clobbering and reentrant teardown in running tests, then integrate only after separate production adapter exists. No scene/world input authority is conferred by this review.
