# Scene View restore/resize lifecycle integration seam — static audit

OCP: `DIALECTIC-GRID-DG-SV-RESTORE-RESIZE-SEAM-FU-20261120-8015D9-C-20261120-8C826B`  
Unique identity: `DG-SV-RESTORE-RESIZE-SEAM-FU-20261120-8015D9-C`  
Parent: `DIALECTIC-GRID-20261120-SCENE-TEARDOWN-GRAPHICS-VISIBILITY-20261120-8015D9`

## Verdict and evidence boundary

**Integration contract missing; cannot mark lifecycle behavior passing.** The pinned candidate `agent/dg-scene-view-oracle-20261120` (`c91888f`) adds `docs/architecture/scene-view-v1-contract.md`, test-only fixtures and `tests/scene_view_contract.rs`, but no production `src/scene_view.rs` or browser adapter. The candidate explicitly calls its schema proposed and denies a production export (`git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md:3,7-9,40-44,53`). Existing tests stage/validate scene data atomically, not GPU/DOM lifecycle events (`git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs:214-259,269-289`). All R4/R5/R8/R9/R13 schedules in `docs/reviews/scene-view-teardown-races-followup.md` (explicit schedules) and `docs/reviews/scene-view-teardown-surfaces-check.md` (R4–R9/R13 permutations) are **proposed**, not executed. This review was HOST-only, static; no browser/GPU/npm, network Git, deployment, or lifecycle test execution.

## Public Arcade declarations versus required adapter

File:line references below are from read-only `/home/user/code/arcade-runtime/src/`; absence claims apply to the *inspected public declarations*, not all possible internal implementations.

| Existing declaration | Proven capability | Missing scene-view lifecycle contract |
|---|---|---|
| `sprites.d.ts:1-46,47-67` and `index.d.ts:473-501` | 2D canvas/offscreen contexts, sprite-frame drawing, placement/smoothing options | No mount identity, context-loss subscription, surface-generation check, resize observer, RAF ownership or resource disposal contract on the draw call. |
| `ui.d.ts:1-30,32-47`, `index.d.ts:2741-2769` | UI drawing, themes, focus/text/notice helpers | No automatic canvas semantic tree, DOM mirror, stale-listener fence or authority/scene subscription coupling. |
| `index.d.ts:2793-2797,2823` | Safe-area layout computation; explicit text-cache `clear()` | Layout calculation is not a canvas backing-store resize, DPR validation, observer ordering or surface-scoped cache invalidation. |
| `index.d.ts:2230-2269` | An **optional different Pixi runtime** exposes `resize`, `resizeFromTarget`, `start/pause/resume`, `track`, texture unload and `destroy` | Merely having these methods does not promise event-generation fencing, WebGL context-restored ordering, latest-DPR ownership or exactly-once partial-failure cleanup. No evidence the proposed Lane 09/10 adapter actually uses this runtime. |
| `index.d.ts:1766-1775` | Stage service scope tracks resource/disposer and async release | No cross-surface stale-asset or synchronous reentrant event guarantee in the declaration. A scope must be paired with explicit adapter generation IDs. |

The source authority remains `src/world.rs:4-8,30-32` (global coordinates/size), while `src/render.rs:34-43,73-79` is terminal rendering. Proposed schema/ticks/revisions are `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md:18-28,34-36,42-44`: graphics changes may not create world/game/governance authority. In particular, `tests/scene_view_contract.rs:224-225` requires `tick = base+1` although contract `:34` states strictly greater and `:36` demands resync on missing ticks. Resolve semantics before wiring lifecycle resync.

## Required adapter boundary (not observed API)

Own a `SceneViewMount` per mounting generation, with immutable installed projection and separate producer epoch/subscription, RAF ID, listener IDs, observer ID, pending size plus DPR, and `Surface` records `{generation, identity, contextState, handles, assetRequests}`. All browser listeners/callbacks capture their mount generation and active identity; graphics callbacks additionally capture surface generation and request identity. Invalidate generation **before** cancellation/disconnection/disposal; release handles from their original surface ownership set (never through a replaceable global texture pointer). A deferred callback must check the fence on entry *and* before committing after any await.

R4 and R5 require separate old/new context listener identities; a late event from a removed listener must not dispose the newly restored surface. Context loss invalidates old GPU resources, stops drawing/RAF, while coherent producer data can remain independent of graphics; restoration creates a fresh surface identity and draws only a verified projection. When continuity is unverified, request exactly one full snapshot, without tick/revision fabrication.

R8 and R9 require the latest valid resize tuple `(width,height,DPR)`, with explicit monotonically increasing resize observation identity; stale observer duplicates cannot rewind it. Resize while context is lost updates *desired size only*, never allocates. On restore, apply the latest desired size to a fresh surface before any first draw. Zero dimensions, nonfinite or nonpositive DPR suspend allocation; scene projection remains intact. Distinguish CSS viewport from backing pixels and verify allocation dimensions and draw transform from one size record.

R13 requires unmount generation invalidation to dominate pending restored events: no re-created context, no RAF, no subscriptions, no listener registration. Disposal failure must still attempt all other owned handles; synchronous callbacks raised by dispose cannot cross the generation fence.

## Stale callback enumeration and deterministic falsifiers

| Event / race | Required forced-delivery assertion |
|---|---|
| Old RAF after loss/resize/unmount | Zero draw, next RAF, allocation, projection install, snapshot request or authority call; obsolete `surface_generation` cannot paint new context. |
| Old async sprite-image/texture completion after restore | Zero upload/attach/new allocation; orphan result disposed at most once, no new surface ownership leak. |
| Old `contextlost` listener after restore (R5) | Current restored surface, context state, size and current projection unchanged; listener removal alone is insufficient without identity check. |
| Old `contextrestored` listener after unmount (R13) | Zero new context, listener, observer, RAF, draw, subscriptions or graphics handles. |
| Stale or duplicated ResizeObserver delivery (R8) | Final buffer/viewport/DPR equal newest valid observation; no old-dimension reversion, no presentation tick advancement. |
| Old resize/RAF/asset completion around loss + second resize (R9) | No lost-phase allocation; only post-restore surface receives latest valid dimensions and assets; no disposed-surface live handles. |
| Late producer delta/snapshot in lost phase (R4) | Install only validated contiguous epoch/lineage and atomic projection; otherwise one resync; no half-installed scene. |
| Reentrant callback from cancel/dispose or allocation failure | Generation already invalid; dispose remaining resources exactly once; no post-teardown work. |

**Acceptance assertions for a future fake harness:** (1) FIFO scheduler with forced delivery of canceled events, two tie-order variants and bounded permutation seeds for R4/R5/R8/R9/R13, ≤1000 events; (2) each allocated handle owned by exactly one surface, effectively disposed exactly once, no survivors after unmount; (3) stale callback has empty side-effect-log suffix; (4) render allowed only when mounted, visible, context available, current size/DPR valid, projection coherent; (5) lost-phase zero allocations, restored/unmounted zero resurrection; (6) source tick/world/rules/epoch unchanged by context, resize or visibility events; (7) `authorityCall == 0` even on fault injections; (8) no acceptance based on source fixture tests alone.

## Independent verification and open follow-ups

Independent static cross-check: candidate branch tree lists `tests/scene_view_contract.rs` but no production scene-view adapter; exported sprite/Canvas UI function signatures lack lifecycle state arguments; Pixi runtime has generic lifecycle methods but no declared generation policy. These three sources converge on a missing **integration ownership contract**, not proof of a runtime bug.

1. **R5/R13 listener identity:** independently inspect any subsequent adapter for removed-listener forced delivery and synchronous teardown reentrancy; deliver a standalone static counterexample matrix with source:line references.
2. **R8/R9 size/DPR precedence:** independently model out-of-order observer notifications, resize during context loss, invalid DPR/zero sizes and restoration; deliver a state-transition and acceptance matrix with precise size provenance.
3. **R4 graphics/projection continuity:** independently verify old asset and RAF fences, producer delta vs snapshot continuity, disposal exceptions and `authorityCall == 0`; deliver a separate static falsification note.

No existing dynamic browser/GPU lifecycle test was run or claimed. All three are narrower verification jobs, not production edit permissions.
