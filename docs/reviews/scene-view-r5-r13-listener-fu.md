# R5/R13 removed-listener and unmount-generation falsification (static)

OCP: `DIALECTIC-GRID-DG-SV-RESTORE-R5-R13-LISTENER-20261120-20261120-E278A7`  
Follow-up identity: `DG-SV-RESTORE-R5-R13-LISTENER-FU-20261120-A`  
Parent: `DIALECTIC-GRID-DG-SV-RESTORE-RESIZE-SEAM-FU-20261120-8015D9-C-20261120-8C826B`  
Baseline: `25b4265`; candidate `agent/dg-scene-view-oracle-20261120`. HOST-only static review, no dynamic tests.

## Verdict, provenance, limitations

**Not proven / integration absent.** The candidate is explicitly a *proposed contract and fixture oracle*, not a production Rust export or Arcade adapter (`git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md:1-9,40-44,53`). The candidate fixture's `apply_delta` stages a clone and installs atomically (`git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs:214-259`), but contains no browser event listeners, context creation, mount token, or teardown. The fixture's contiguous tick rule (`:224-225`) differs in wording from the contract's `strictly greater` plus missing-gap resync (`contract:34-36`), irrelevant to listener identity but relevant to concurrent producer events.

Arcade's published Canvas drawing declarations take an explicit drawing context (`/home/user/code/arcade-runtime/src/index.d.ts:473-501`) and its UI drawing primitives likewise take a Canvas context (`:2741-2769`); neither public drawing signature establishes contextlost/restored listener ownership, generation fencing, or unmount behavior. A separate optional Pixi runtime exposes generic resize/destroy methods (`:2230-2269`), and stage resource tracking has disposers (`:1766-1775`); these do not themselves establish removed-listener event rejection. This is an **absence in inspected declarations and candidate**, not a claim about every private Arcade implementation.

The parent audit (`docs/reviews/scene-view-restore-resize-seam-fu.md`, 'Required adapter boundary') requires distinct old/new listener identities and generation invalidation before cleanup. The teardown oracle (`docs/reviews/scene-view-teardown-races-followup.md`, R5/R13/R14) and surfaces check (`docs/reviews/scene-view-teardown-surfaces-check.md`, R5/R13) describe *proposed* forced-delivery schedules, not executed evidence.

## Reference state and exact inertness contract

Model `Mount=(g,live,contextState,surfaceId,surfaceGeneration,listenerSet,rafSet,resourceSet,projection,producerEpoch)`; each listener record is `{id,kind,g,registrationEpoch,active}`. Registration epochs and listener IDs never recycle within the harness, even when DOM canvas identity is reused. On loss, invalidate the old surface generation before disposing graphics; restoration creates a **new** surface ID and listener registration epoch where replacement occurs. On unmount, set `live=false` and increment `g` **before** unsubscribe, removeEventListener, cancelAnimationFrame and disposal calls. Do not trust `removeEventListener` to erase already queued callback closures. Every handler must first match active mount generation, exact active listener ID/registration epoch, and appropriate context transition; callbacks after async yield repeat relevant fencing before commit.

`Z` denotes exact zero side effects from a *forced stale callback*: `Δ{draw,scheduleRAF,cancelRAF,allocateContext,allocateSurface,disposeSurface,listenerAdd,listenerRemove,observerObserve,subscribe,unsubscribe,requestSnapshot,installProjection,DOMWrite,authorityCall}=0`; also identical context state, surface ID/gen, live handle sets, projection canonical bytes, presentation tick, world/rules revisions and producer epoch. Cleanup itself may have authorized effects; capture audit-log position immediately before the forced callback and assert its **suffix** is empty. `authorityCall=0` over each full schedule. An accepted current active loss is **not** expected to satisfy Z: it must invalidate and release its currently owned surface exactly once.

## Eight explicit event schedules (future fake scheduler, not run)

| ID | Delivery schedule (force canceled callbacks) | Exact assertions / failure witness |
|---|---|---|
| L1 R5 late loss | mount g1, listener loss#1, surface S0; active loss#1; restore creates S1 and replaces loss#1 with loss#2; force loss#1 | Z; S1 remains live/available with same size/projection; failure if `if mounted` alone disposes S1. |
| L2 R5 reverse control | mount S0/loss#1; deliver loss#1 **before** restoration; restore S1/loss#2 | Valid loss disposes S0 exactly once; restore S1 once; proves harness actually delivers legitimate listeners. |
| L3 R5 duplicate stale | L1 then force loss#1 twice, interleave active RAF(S1) | Each stale callback Z, RAF may draw only S1, no S1 disposal and no context-state rewind. |
| L4 R5 ID/DOM reuse | mount g1/S0; loss, restore S1 on same canvas object; force old loss#1 while new loss#2 active | Z for #1 despite same DOM node and g; active loss#2 in negative control invalidates S1 exactly once. Compare registration identity, not DOM identity or event type. |
| L5 R13 late restore | mount g1/S0; active loss; queue restore#1; unmount invalidates g1, removes listeners; force restore#1 | Z; no context acquisition, RAF, listener/observer/producer subscription, graphics creation or projection installation; owned handles empty after cleanup. |
| L6 R13 remount ABA | g1 loss/unmount; remount g2 using same DOM element; force g1 restore#1, then deliver g2 valid restore | Forced g1 event Z and cannot mutate g2; valid g2 event alone may create g2 surface when context lost. IDs/gens are distinct. |
| L7 R13 synchronous remove reentry | g1 loss; unmount starts, generation invalidated; fake `removeEventListener` synchronously calls queued restore#1 | Reentrant callback Z; other listeners, RAF, subscriptions and graphics still released once; no new registrations. Fails if invalidation occurs after `remove`. |
| L8 R13 synchronous dispose + double unmount | g1 loss; unmount; fake `dispose(S0)` fires restore#1 and a second unmount; later force restore#1 again | Both restores Z; nested unmount makes zero **additional external cleanup calls**, no surface resurrection; each preexisting handle effectively disposed once, all others attempted even if one disposer throws. |

For L1/L5/L7 also swap same-step delivery order (`event→restore/unmount` versus `restore/unmount→event`). The former is allowed to act only while current; the latter must satisfy Z. Keep an append-only per-ID audit, use monotonically allocated identities, forced delivery independent of active flags, cap events at 1000, and report trace on a future failure.

## Independent negative controls

1. **Active listener control:** `loss#2` delivered while S1 is active must transition available→lost and release S1 once. A harness that ignores *every* loss callback falsely passes L1.
2. **Active restore control:** current `restore#2` delivered on a live lost g2 can allocate exactly one new S2 and schedule RAF only if valid projection, size and visibility allow it. A harness that ignores every restore falsely passes L5/L6.
3. **Removed-listener control:** forcing an inactive callback must actually invoke its closure (enter-count increases), then return with Z. Merely skipping queue delivery is invalid.
4. **Reentrant cleanup control:** injected `remove` or `dispose` callback must execute synchronously inside cleanup (observed nested entry) and see invalidated g; absence of injection is not acceptance.
5. **Identity failure mutant:** replace `listenerId === activeId` with `mounted` only; L1/L4 must fail by disposing S1. Replace `g === currentG` with DOM equality; L6 must fail. Move generation invalidation after cleanup; L7/L8 must fail.
6. **Fault isolation:** throw from one disposer, assert attempts for remaining handles and an explicit reported cleanup fault. Never equate a thrown test with a passing disposal guarantee.

## Acceptance and open integration seams

Future implementation must exhibit exact listener function identity on add/remove, active registration epoch or token verification on delivery, mount generation invalidation before any reentrant external API, surface ownership and exactly-once cleanup, and no resurrection after unmount. Listener removal is necessary but not sufficient. Mount generation alone is insufficient for R5 when loss#1 and loss#2 inhabit the same g; listener epoch/ID is essential. Graphics surface generation alone is insufficient for R13 when unmount and remount reuse a DOM node.

No browser, GPU, npm, tests, network Git, deploy, or source edits were performed. This is a falsification specification, **not** dynamic proof of implementation correctness. Open follow-ups: (A) test listener registration matching under replacement and browser event-target ambiguity; (B) test reentrant teardown when *removal itself* raises and cleanup continues; (C) independently check projection/semantic subscription callbacks cannot resurrect DOM or request snapshots after g invalidation. None authorizes production source changes.
