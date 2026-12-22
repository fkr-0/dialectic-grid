# Scene View — Arcade RAF, abort, and double-dispose fence review

OCP: `DIALECTIC-GRID-20261120-DG-SV-ARCADE-RAF-FENCE-REVIEW-20261120-93BDD8`  
Unique identity: `DG-SV-ARCADE-RAF-FENCE-20261120-A`  
Parent: `DIALECTIC-GRID-DG-SCENE-ADAPTER-ARCADE-RESOURCE-LIFECYCLE-20261-20261120-97F3C8`  
Scope: HOST-only source review, 2026-11-20. **No Node, browser, GPU, npm, network Git, hardware, or runtime harness was executed.**

## Verdict and evidence boundary

**Arcade does not manage scene RAF, subscription lifetime, image acquisition or abort.** Sprite declarations reexport drawing helpers (`/home/user/code/arcade-runtime/src/sprites.d.ts:47-67`); the frame entrypoint takes a caller-provided `CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D` and `CanvasImageSource`, returning *synchronous geometry*, not a pending task or disposer (`src/index.d.ts:473-501`). Implementation asserts a supplied image and context, synchronously invokes `drawImage` and restores context in `finally` (`src/index.js:1296-1302,1311-1314,1338-1365`). Contact sheet explicitly assigns image loading and URL ownership to consumers (`src/index.js:1453-1457`); its opt-in resize modifies the caller canvas (`:1461-1464`). The inspected UI entrypoint only reexports helpers (`src/ui.d.ts:1-47`); notice queue has `clear`, no `dispose` (`src/index.d.ts:3020-3037`), and its `step` advances notice lifetime (`src/index.js:10812-10825`), not scene time.

These are **bounded affirmative source observations**, not a universal assertion that no other Arcade subsystem schedules RAF or has a lifecycle. No Arcade API is demonstrated that cancels a Scene View `requestAnimationFrame`, unsubscribes the consumer's scene stream, aborts image fetch/decode, closes consumer-owned bitmaps, or restores the Scene View projection. Prior documents `docs/reviews/scene-view-arcade-resource-lifecycle.md:25-53` and `docs/reviews/scene-view-adapter-seam-followup.md:18-60` specify **proposed adapter invariants**, not implemented library behavior.

## Proposed adapter-local state and ownership

- State: `{generation, mounted, disposed, abortController, subscriptionDisposer, pendingRaf, projection, sizeRevision, visibility, contextReady, assetSlots, ownedResources}`; `generation` monotonically changes on mount replacement/dispose; `sizeRevision` changes on resize. Every asynchronous callback captures generation; size-dependent tasks also capture sizeRevision. Epoch/tick from producer are distinct from mount generation and sizeRevision.
- `paint()` schedules at most one RAF when mounted, not disposed, context ready and visible. It clears the handle *on entering the callback only if it still matches its captured token*, checks generation and sizeRevision, and reads one coherent immutable projection. A canceled callback may still fire: cancellation is advisory, generation guard is authoritative.
- `dispose()` is idempotent and reentrancy-safe: set disposed and increment generation **before** calling any external abort/unsubscribe/cancel/remove/release handler; clear each owned handle before invoking its handler, so synchronous reentry cannot double release. Unsubscribe may synchronously emit; it must encounter the fence. Never close borrowed images/canvas. Preserve safe teardown despite an individual disposer throwing (collect/report errors after attempting remaining cleanup).
- Image acquisition: `AbortSignal` may stop transport but does not guarantee a pending decode callback never settles. Success after fence releases **newly created, owned** decode results exactly once without install/draw; error after fence is consumed/logged without unhandled rejection and without semantic/graphics mutations. If the same image object can be shared, a reference/owner ledger—not object identity alone—governs close/revoke. A promise cannot both fulfill and reject; use **two distinct deferred requests** to cover resolve and reject.
- Resize: bump sizeRevision, invalidate layout/DPR caches, cancel old RAF token and request a coalesced replacement. Preserve producer epoch, render tick and global 144×20 tile identity. A renderer may clear the bitmap during canvas size reset, but no producer delta is fabricated.
- Semantic/focus updates are derived from the same accepted projection. A stale callback never publishes semantic UI, notice, focus, or snapshot requests. Failure to draw may report one current-generation accessible error, not permit world edits. The adapter port in `docs/reviews/scene-view-adapter-seam-followup.md:35-47` is illustrative, not in Arcade declarations.

## Fully deterministic fake scheduler **specification — not executed**

Define a pure fake interpreter with FIFO ids, explicit monotonically allocated tokens, and an append-only event log. No browser or Node runtime is required to *specify* the protocol; an eventual harness must implement it without actual timers:

```text
FakeRAF:
  request(cb): id = ++nextId; callbacks[id]={cb,canceled:false}; log("+raf",id); return id
  cancel(id): if known then callbacks[id].canceled=true; log("cancel",id)
  fire(id): if known and !canceled then callbacks[id].cb(); log("fire",id)
  fireEvenIfCanceled(id): invoke stored cb regardless of canceled; log("force",id)
DeferredImage:
  create(key,gen): produce independent one-shot pending slot, log("image:start",key,gen)
  resolve(slot,ownedBitmap): consume slot once, log("image:resolve",slot); run callback
  reject(otherSlot,error): consume other slot once, log("image:reject",slot); run catch
  negative: attempting resolve then reject *same* Promise is ignored by Promise semantics
FakePort: subscribe(handler) returns idempotence-observed spy off(); emit(snapshotOrDelta)
FakeAbort: abort() records call, flips signal.aborted, optionally synchronously invokes handler
FakeResize: deliver(size,dpr,sizeRevision) even after unregister to simulate queued callback
FakeCanvas: save/translate/scale/drawImage/restore log calls; optional drawImage throw
Ledger: resources each {id, owner:"adapter"|"borrowed",gen,releases}; close/revoke records exactly once
Counters: rafPendingMax<=1; acceptedProjection; paints; semanticWrites; focusWrites;
          noticeWrites; snapshotRequests; abortCalls; unsubscribeCalls;
          close[id]; revoke[id]; removeListenerCalls; ignoredStaleCallbacks
```

Harness should implement `tick()`/manual delivery without wall-clock reliance and assert the complete ordered log (strip only documented token allocation metadata, never sort order). Make `dispose` reentrant via synchronous abort and unsubscribe callback injection. Verify all callbacks are fenced **before** they can mutate state; guard on both generation and disposed, not merely `signal.aborted`.

### Exact expected event logs (normative proposals, no executed test)

Notation: `g1` mount generation; RAF token `r1`; `owned:b1` decoded asset, `url:u1` owned URL; `A:t12` accepted immutable projection. `fence:g2` is synchronous state change before external cleanup. Token allocation and event ordering are fixed by the fixture.

**Unmount, including cancellation that fails to suppress callback:**
```text
mount:g1
subscribe:s1
snapshot:request:initial
snapshot:install:A:t12
raf:request:r1
image:start:q1:g1
dispose:fence:g2
abort:call:1
unsubscribe:s1:1
raf:cancel:r1
listeners:detach:1
owned:u1:revoke:1
raf:force:r1
raf:stale:g1
image:resolve:q1:owned:b1
image:stale:g1
owned:b1:close:1
```
Final assertions: `draw=0, semanticWritesAfterFence=0, focusWritesAfterFence=0, noticeWritesAfterFence=0, snapshotRequestsAfterFence=0, abortCalls=1, unsubscribeCalls=1, cancelCalls(r1)=1, revoke(u1)=1, close(b1)=1`. Any pre-fence snapshot install is allowed; paint has not fired.

**Rapid resize 320@1 → 640@2 → 480@1.5, with forced canceled callbacks:**
```text
mount:g1
snapshot:install:A:t12
raf:request:r1:size0
resize:640@2:size1
raf:cancel:r1
layout:invalidate:size1
raf:request:r2:size1
resize:480@1.5:size2
raf:cancel:r2
layout:invalidate:size2
raf:request:r3:size2
raf:force:r1
raf:stale-size:size0
raf:force:r2
raf:stale-size:size1
raf:fire:r3
draw:A:t12:480@1.5
```
Final: one draw, size 480@1.5, all live RAF tokens accounted for, `renderTick=12` and world tile indices unchanged; neither stale callback may clear `r3` or schedule `r4`. If resize events are instead microtask-coalesced, adjust request/cancel counts but keep one final paint.

**Double-dispose with synchronous reentry and two deferred outcomes:**
```text
mount:g1
subscribe:s1
image:start:qSuccess:g1
image:start:qError:g1
owned:u1:create
dispose:fence:g2
abort:call:1
abort:reenter:dispose
dispose:noop
unsubscribe:s1:1
unsubscribe:emit:late
subscription:stale:g1
listeners:detach:1
owned:u1:revoke:1
dispose:explicit-second
dispose:noop
image:resolve:qSuccess:owned:b1
image:stale:g1
owned:b1:close:1
image:reject:qError:decode-failed
image:error-stale:g1
```
Final: `abortCalls=1; unsubscribeCalls=1; revoke(u1)=1; close(b1)=1; borrowedClose=0; unhandledRejections=0; postFenceDraw/semantic/focus/notice/snapshot=0`. Exact log permits no second cleanup or RAF request. Independently inject `unsubscribe` throwing and assert other cleanup still runs, with failure captured.

## HOST-only static assertion plan and negative controls

These are **commands to execute in a later bounded review**, not executed tests. They do not run Node/browser and must be checked against exact line windows, not misleading whole-file matches:

```sh
rg -n 'drawArcadeSpriteCanvasFrame|drawArcadeSpriteCanvas|drawArcadeSpriteContactSheetCanvas' /home/user/code/arcade-runtime/src/sprites.d.ts
sed -n '473,501p' /home/user/code/arcade-runtime/src/index.d.ts
sed -n '1311,1369p' /home/user/code/arcade-runtime/src/index.js
sed -n '1453,1464p' /home/user/code/arcade-runtime/src/index.js
sed -n '3020,3037p' /home/user/code/arcade-runtime/src/index.d.ts
```

Positive assertions: sprite entrypoint and alias exist; return type is `ArcadeSpriteFrameGeometry`; image is mandatory `CanvasImageSource`; implementation contains `context.drawImage` in `try` with `context.restore` in `finally`; contact sheet documents caller image and URL ownership. **Negative control A:** search the *bounded sprite implementation function* for `requestAnimationFrame|cancelAnimationFrame|AbortController|signal|fetch|createImageBitmap|\.close\(|URL\.revokeObjectURL|subscribe|dispose` and expect zero matches. **Negative control B:** search the *bounded sprite signature* for `Promise|AbortSignal|dispose|unsubscribe` and expect zero. **Negative control C:** search notice queue declared return object lines 3024-3037 for `dispose` and expect zero, but `clear` and `step` must match. A deliberately broad search over all `index.js` must **not** be used to infer sprite ownership because independent subsystems may contain RAF or context hooks (`docs/reviews/scene-view-arcade-resource-lifecycle.md:20,60-63`). Static checks alone do not prove cancellation behavior, reentrant disposal, or decoded-resource release.

## Open independent follow-ups

1. Fake-scheduler cancellation vs forced callback and token-clearing correctness: implement pure deterministic harness specification on independently owned report/test fixture path, including stale callback after remount and synchronous abort reentry; no production edits.
2. Deferred decode ownership: two independent resolve/reject slots, URL/bitmap exact-once ledger, ownership transfer, shared image and thrown disposer negative controls.
3. Resize/context/semantic coherence: adversarial old size callbacks, projection epoch/tick separation, WebGL-vs-Canvas2D boundaries and semantic notice/focus parity.

No runtime assertions executed; results require separate follow-up evidence, not dispatch receipts. Baseline HEAD observed `25b4265de3afcd0847f22a4fe389b73e6662857a`; pre-existing untracked paths are deliberately preserved.