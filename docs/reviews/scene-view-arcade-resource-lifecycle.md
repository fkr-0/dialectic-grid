# Scene View v1 — Arcade Canvas resource ownership and lifecycle review

OCP: `DIALECTIC-GRID-DG-SCENE-ADAPTER-ARCADE-RESOURCE-LIFECYCLE-20261-20261120-97F3C8`  
Follow-up: `DG-SV-ADAPTER-FU-B-20261120-198CA1`  
Parent: `DIALECTIC-GRID-DG-SV-FU-ADAPTER-SEAM-20261120-792945-C-20261120-198CA1`  
Mode: HOST-only static inspection, 2026-11-20. **No browser, GPU, Node/npm execution, runtime scene adapter, or tests were run.**

## Result

**The Arcade sprite API is a synchronous Canvas2D drawing primitive, not an image/RAF/scene-resource manager.** The consumer must own image acquisition, cancellation, subscriptions, animation scheduling, canvas attachment/size, context lifecycle and disposal. The scene-view contract is still a candidate, not a deployed serialization/export or Arcade adapter.

| Question | Observed declaration / implementation | Contract implication (proposal, not library guarantee) |
|---|---|---|
| Sprite surface | `/home/user/code/arcade-runtime/src/sprites.d.ts:1-67` reexports symbols from `index.js`; `src/index.d.ts:473-501` accepts Canvas2D or OffscreenCanvas2D context, preexisting `CanvasImageSource`, frame and draw options, returns geometry. | Adapter supplies an already usable image and owns its life. |
| Drawing semantics | `src/index.js:1296-1302` validates context shape; `:1311-1365` immediately calculates geometry, calls `save/translate/scale/drawImage`, restores in `finally`; `:1368-1369` alias. | No await, RAF, ready/error promise, image reclamation or returned unsubscribe/disposer. A failed draw propagates but the context restore runs; catch failure at adapter boundary. |
| Contact-sheet path | `src/index.d.ts:503-510,591-595`; `src/index.js:1453-1477` says images are provided by the consumer and loading/chroma/URL ownership remain external; optional `resizeCanvas` mutates dimensions `:1461-1464`. | Review renderer cannot be treated as a scene resize manager. Avoid `resizeCanvas` unless deliberately owning that canvas. |
| Resolution | `src/index.js:701-725` resolves rectangle and anchor without asynchronous fetch; frame cache type `src/index.d.ts:365-378` specifies only `get/set`. | Any eviction, cache clear, image decode, Object URL revoke and ImageBitmap.close are consumer obligations; do not infer cache cleanup. |
| UI helpers | `src/ui.d.ts:1-47` exports Canvas HUD, focus, preferences, notices. `src/index.d.ts:3020-3037` declares notice queue `push/current/step/dismiss/clear/snapshot`, no `dispose`. `src/index.js:10741-10807` emits events, dedupes by key and bounds capacity; `:10812-10820` advances notice lifetime, not game/scene tick. | Adapter must disconnect *its own* event listeners, clear owned queues where appropriate, and keep ARIA status in separately owned semantic UI. Do not equate queue dedupe with accessible live-region coalescing. |
| Preference/cache | `src/index.js:9925-9950` creates event bus and state; `:9990-10005` text cache has explicit `clear`. | Flush text measure cache on font/DPR/text-scale changes; unsubscribe adapter listeners through the event bus's verified subscription contract, not an assumed scene API. |
| Context-loss scope | `src/index.js:6343-6344,6777-6778` registers/removes **WebGL** context listeners in another subsystem, not in sprite Canvas2D function `:1311-1365`. | Never attribute WebGL reinitialization to the sprite entrypoint. Canvas2D invalidation/resize must be detected and handled by adapter, WebGL only if adapter actually uses it. |
| Producer schema | Candidate `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`, lines 3-9,13-30,32-44: global 144×20 tiles, viewport width ≤48, independent render_tick; delta tick strictly greater while text separately demands gap resync. | Implement explicit epoch and exact sequential tick acceptance before resource creation; don't use image load completions to advance producer tick. |

The reviewed prior hypothesis `docs/reviews/scene-view-adapter-seam-followup.md:18-50,62-80` is a useful *proposal* but has no implementation authority. Especially, its AbortSignal, generation, dispose and context-restore behavior is absent from the Arcade sprite declarations. Candidate `render_tick > base` is insufficient to detect missing integer ticks; use `next=base+1` or an explicit coalescing protocol. A preference/notice event bus is not proof that DOM focus, ARIA or subscription teardown happens automatically.

## Ownership and state transitions (proposed adapter)

1. `mount`: assign fresh opaque generation/epoch fence; create a single AbortController; register subscription, resize/context listeners, visibility observer; request full snapshot. No resource draws until a validated coherent snapshot is installed.
2. `load(image)`: treat loading/decoding as asynchronous and non-cancellable in the general case even if the initiating request is abortable. Hold owner-specific release callbacks for decoded ImageBitmap, object URL, HTMLImageElement handlers and caches. On completion recheck generation, aborted/disposed state and current scene/image key **before** publishing or drawing; stale results are released.
3. `render`: schedule at most one RAF. On callback clear the pending handle; check generation and live visibility/context; derive drawing solely from the *same installed immutable projection*. Any draw failure leaves state coherent and reports an accessible noninteractive fallback. Never route Canvas hitboxes directly into world edits.
4. `suspend`: cancel pending RAF, release transient graphics if policy requires; continue consuming ordered scene deltas or mark continuity uncertain and request snapshot on resume. Visibility changes are not authoritative ticks.
5. `resize`: invalidate canvas dimensions, DPR, cached pixel/text metrics, layout, and schedule one render; don't mutate global tile indices or synthesize world/rules/render versions. Fence stale ResizeObserver/image callbacks.
6. `context lost/restored`: stop drawing and mark resources dirty. On restoration recreate only adapter-owned graphics resources, flush dependent caches, and request coherent snapshot if source continuity is uncertain. For Canvas2D, explicit resize/recreation is a separate case; do not promise WebGL events.
7. `dispose`: first invalidate generation, then abort, unsubscribe, cancel RAF, detach observers/listeners, close/revoke *owned* resources, clear caches, remove semantic consumers. A second disposal is a no-op. Never dispose caller-owned images merely because a frame was drawn.

**Resource ledger** to specify in implementation: `{kind,owner,generation,create,release,live}` with exactly-one release for owned resources; borrowed CanvasImageSource and caller canvas are never destroyed by adapter. Bounded LRU for images, no duplicate load per key, a hard budget for pending loads and size/DPR-derived caches. Image decode failure must still leave semantic status available; fallback is an explicit unknown-texture graphic, not substitution of a real world material ID.

## Deterministic fake scheduler acceptance plan — **not executed**

Fake surfaces: controllable FIFO RAF queue with `request/cancel/fireEvenIfCanceled`; deferred image decode successes/errors; recorded AbortSignal; subscription emitter returning spy unsubscribe; ResizeObserver and context/visibility listener registry; fake Canvas context recording `drawImage/save/restore`; owned resource ledger and semantic update spy. Use immutable fixtures A/epoch-a and B/epoch-b; assert all counters after each synthetic event.

| Reproducible action sequence | Assertions |
|---|---|
| mount g1 → install A:t12 → request RAF twice → flush | one scheduled RAF at a time, one coherent paint A:t12, no mixed-version DOM |
| schedule RAF g1 → dispose → invoke stale callback even if canceled | zero draw, focus, live-region and notice writes; RAF canceled; subscription removed exactly once |
| start deferred image for g1 → abort/dispose → resolve then reject stale async paths | no `drawImage`, state install or unhandled rejection; owned decoded bitmap closed once, object URL revoked once; borrowed image never closed |
| dispose twice → late subscription event/resize/restore | no exception, duplicate release, queue growth, snapshot or painting |
| resize 320→640→480 with prior queued RAF and DPR change | final canvas size/layout from latest event; stale size work ignored; one next paint; producer tick and global tile indices unchanged |
| context lost → pending RAF and image resolve → restore | no drawing while lost; rebuilt owned caches once; request coherent snapshot when continuity uncertain; semantic mirror remains available |
| suspend → source emits t13,t14 → resume | either both versions processed without drawing then latest paint, **or** mark uncertain and request full snapshot; never apply t14 to installed t12 |
| epoch-a:t12 → delta tick14 gap → snapshot epoch-b:t0 → old callback epoch-a | one resync; previous projection unchanged until new snapshot; stale image, RAF and event ignored |
| helper `drawImage` throws | `restore` still called (implementation `src/index.js:1338-1364`); adapter catches error and keeps semantic mirror/state coherent |

Test oracle: counter log and expected ordered events (e.g., `abort→unsubscribe→cancelRAF→removeListeners→releaseOwned` after a preceding generation fence). Test `fireEvenIfCanceled` deliberately: cancellation alone is not an adequate stale-work barrier. Prohibit real browser APIs, GPU and network in this unit-harness plan. Add static read-only declaration assertions separately for positive API presence and negative absence of resource lifecycle promises.

## Reproducible HOST-only observations (actually executed)

Commands run through projmgrauth `run_workspace_command`; all exit 0 except not-applicable absence checks, no source modifications:

- `git status --short --branch` → `## main...origin/main [ahead 4]` plus preexisting untracked `agent-prompts/`, `bridge.yml`, `docs/release-review/`, `docs/reviews/`, `prompts/`. Preserve them.
- `nl -ba /home/user/code/arcade-runtime/src/sprites.d.ts` → lines 1-67 export/reexport only; `nl -ba .../ui.d.ts` → lines 1-47 Canvas/UI reexports.
- `rg -n 'function drawArcadeSpriteCanvasFrame|function drawArcadeSpriteContactSheetCanvas|function resolveArcadeSpriteFrame|contextlost|contextrestored|requestAnimationFrame|ImageBitmap|createImageBitmap|new Image\\(' /home/user/code/arcade-runtime/src` → sprite frame implementation `index.js:1311`, contact sheet `:1457`, resolver `:702`; WebGL listeners `:6343-6344,6777-6778`; RAF occurrences elsewhere `:5800,7064,7154`. This search is a source-location inventory, **not** a global proof of absence.
- `rg -n 'ArcadeSpriteFrameCache|ArcadeSpriteCanvasContext|ArcadeSpriteCanvasDrawOptions|drawArcadeSpriteCanvas|createArcadeNoticeQueue|createTextMeasureCache' /home/user/code/arcade-runtime/src/index.d.ts` → cache `:365`, Canvas contract `:473-501`, notices `:3020`, text cache `:2823`.
- `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md` → proposed contract, not a shipped interface; `git status --porcelain=v1 docs/reviews/scene-view-arcade-resource-lifecycle.md` initially empty.

## Open follow-ups

1. Independent pure fake-scheduler harness verifying RAF/callback fencing, abort/unsubscribe, racey image decoding, exact-once release, double-dispose; produce HOST-only evidence and no browser.
2. Independent Canvas/context/resize/asset ownership probe: differentiate Canvas2D reset from WebGL subsystem lifecycle, unsupported/failed image readiness, resource ledger and cache invalidation, static oracle only.
3. Independent integration seam validator: candidate schema vs adapter generation/epoch, strict tick gaps, semantic focus/ARIA mirror and authority separation; executable fake projection cases, no production edits.

No source code, runtime browser, actual GPU drawing or integrated adapter test is claimed. The three follow-ups must be verified independently; dispatch receipts alone never qualify their results.
