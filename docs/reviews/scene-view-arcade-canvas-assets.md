# Scene View — Canvas2D/context/asset ownership boundary

OCP: `DIALECTIC-GRID-20261120-DG-SV-CANVAS-ASSETS-REVIEW-20261120-CC858E`  
Identity: `DG-SV-ARCADE-CANVAS-ASSETS-20261120-B`  
Parent: `DIALECTIC-GRID-DG-SCENE-ADAPTER-ARCADE-RESOURCE-LIFECYCLE-20261-20261120-97F3C8`  
2026-11-20; HOST only. Original sources and production code read-only. No browser, GPU, npm, network Git, deployment or device access.

## Finding and authority boundary

The exported sprite draw API receives a **borrowed** `CanvasImageSource` and a borrowed Canvas2D/OffscreenCanvas2D context (`/home/user/code/arcade-runtime/src/index.d.ts:473-501`; reexport `src/sprites.d.ts:1-67`). `drawArcadeSpriteCanvasFrame` synchronously checks basic context methods and image truthiness, performs `save → transform → drawImage → restore` in `finally` (`src/index.js:1296-1302,1311-1366`). It neither loads/decodes images nor returns a disposer. A truthy but unusable source is only rejected when the context's draw operation fails, so any source-readiness guarantee is **unknown/undeclared**, not an API promise.

`drawArcadeSpriteContactSheetCanvas` explicitly leaves image acquisition, chroma and URL ownership to the caller (`src/index.js:1453-1459`). Its `resizeCanvas:true` writes **both** `context.canvas.width` and `.height` (`:1461-1464`), then clears/fills and draws available entries (`:1465-1488`). Missing image/frame entries are skipped (`:1475-1477`); a broken but truthy source can throw via the frame helper. No per-entry error isolation or async decode wait is established. Width/height reassignment resets Canvas2D drawing state in actual browser semantics; the fake host context below verifies the property mutation, **not** browser reset behavior. Do not enable resize on a shared consumer canvas without explicit ownership and reinitialization.

The `webglcontextlost` / `webglcontextrestored` event handlers in `src/index.js:6315-6344`, removed by another runtime's `destroy` at `:6766-6780`, govern that separate WebGL-oriented runtime, **not** the sprite helper. They do not establish Canvas2D recovery, bitmap recreation or adapter disposal. `src/ui.d.ts:1-47` reexports HUD/Text UI helpers; text cache has an explicit `clear` contract (`src/index.d.ts:2823`, implementation `src/index.js:9990-10005`). Sprite frame inspection caches declare only `get/set` (`src/index.d.ts:365-378`); no eviction, close or clear is declared.

## Resource ledger — proposed consumer contract, not Arcade guarantee

| Resource | Owner / origin | Lifetime and release | Evidence / uncertainty |
|---|---|---|---|
| Canvas2D/Offscreen 2D context | Host/caller borrowed by sprite helper | Caller handles canvas resize/recreate and context state; helper balances save/restore on draw failure | `index.d.ts:473-501`, `index.js:1338-1365`; lost-context recovery undeclared |
| `CanvasImageSource` passed to sprite or contact sheet | Caller/asset subsystem borrowed | **Never** close or revoke merely because it was drawn; caller decides retirement | `index.d.ts:496,503-505`, `index.js:1453-1459` |
| Newly decoded `ImageBitmap` (if consumer creates one) | Creating consumer | Close once after last use and after generation/async fences; stale completion closes if owned | No `createImageBitmap` or `close` contract in these sprite helpers; proposed |
| HTMLImageElement / decode promise | Loading consumer | Detach owned handlers, handle error/rejection and stale completion; aborting fetch does not prove decode cancellation | Sprite helper only checks truthy image `index.js:1313`; load/decode path undeclared |
| Object URL for image | URL creator | `revokeObjectURL` once after all dependent use; never revoke external URL | Sprite/contact sheet do not create/revoke URL; separate state-bundle download does at `index.js:10213-10227`, not relevant asset ownership |
| Frame inspection/processed-frame caches | Caller-supplied `get/set` implementations | Caller defines eviction, invalidation, budget; ensure no retained dead images/pixels | `index.d.ts:365-385`; no declared disposal |
| Text-measure cache | Caller of `createTextMeasureCache` | `clear()` on font, scale, DPR or applicable style change; caller drops reference on teardown | `index.js:9990-10005`; no auto-DPR binding |
| Contact sheet canvas dimensions | Canvas owner, potentially mutated by helper | `resizeCanvas:true` opt-in only on dedicated canvas; caller reinstates styling/transforms after actual resize | `index.d.ts:556`, `index.js:1461-1464` |
| RAF, event listeners, observer and semantic UI | Proposed scene adapter, not helper | Cancel/unsubscribe/fence once; generation guards late callbacks | Neither sprite entrypoint nor contact-sheet result returns a disposer; prior review `docs/reviews/scene-view-adapter-seam-followup.md:18-50` is design only |

## Executed deterministic HOST checks

Using `node --input-type=module -e` with direct import of original `src/index.js`, a fake Canvas2D object (no DOM/GPU) and zero-entry contact sheets, exit **0**:

1. Fake `drawImage` throws `Error("fake draw failure")`: recorded order `save,draw,restore,fake draw failure`. Verified restoration and exception propagation; no swallowed failure.
2. With initial fake canvas `7×9`, zero-entry sheet and `resizeCanvas:true`, dimensions equal `ceil(result.width/height)`. Verified resize mutation.
3. A second zero-entry sheet with `resizeCanvas:false`, changed layout width, left canvas dimensions unchanged. Negative control for opt-in resize.
4. `createTextMeasureCache` called twice for identical text/style measured once; `clear()` returned 1 and snapshot size became zero.

These checks establish JS helper behavior with fakes. They **do not** test actual browser canvas state reset, real `ImageBitmap.close`, image decoding, context loss, RAF, DOM accessibility, GPU or rendering pixels. Context shape is only method-checked, not DOM-brand-checked; a fake is intentionally valid as negative-control surface.

## Further deterministic HOST-only test plans — NOT executed

| Fault injection | Oracle |
|---|---|
| Missing image, missing frame, truthy but failing image | Missing contact-sheet entry skipped; failing image throws; caller catches and preserves semantic fallback. Validate no claim of image readiness. |
| Fake `save` throws vs `drawImage` throws vs `restore` throws | Save failure precedes try/finally; draw failure calls restore; restore failure may replace prior error. Do not promise exception transparency beyond executed case. |
| `resizeCanvas:true` with shared canvas and pre-set transform/style | Property writes occur; browser reset of transform/style needs separate authorized browser E2E; ensure dedicated canvas policy. |
| Async decoded image resolves after generation change/dispose | Own bitmap closes exactly once, borrowed source never closes; no stale paint, cache insert or UI write. |
| Two consumers reference one bitmap / object URL | Explicit refcount or owner registry prevents premature close/revoke; independently loaded keys have bounded pending loads/eviction. |
| Cache key reused across image version, frame, DPR or font change | Invalidate appropriate asset/frame/text caches; no stale geometry or pixel measure. |
| Canvas2D context unavailable/null, simulated draw error, separate synthetic WebGL event | Adapter falls back without stale draw; WebGL runtime listener behavior must never be attributed to sprite helper. |

## Relation to earlier reviews

`docs/reviews/scene-view-arcade-resource-lifecycle.md` and `docs/reviews/scene-view-adapter-seam-followup.md` propose generation fences, async asset ledger, exact tick continuity, semantic mirror and disposal. These are **adapter obligations**, not implemented Arcade APIs. Asset loads must not drive producer render ticks or world authority. Keep previous coherent snapshot on failure, record accessible status, and request resync when projection continuity is uncertain. Canvas hitboxes do not authorize game edits.

## Follow-ups for independent OCP verification

1. **Fake-error matrix**: own a separate review artifact and pure-host test for `save/restore/drawImage` failure precedence and contact-sheet partial failure; no production edits.
2. **Owned/borrowed asset race ledger**: fake deferred decoder, two-consumer sharing and late dispose, exact-once bitmap close/object URL revoke, cache invalidation; report source-vs-policy distinction.
3. **Canvas resize/context separation**: fake resize/property mutations and negative WebGL event-control; inspect owner responsibility and propose later browser E2E only (never execute browser/GPU).

No original source change, code commit or hardware qualification claimed. Git baseline remains `main` ahead 4 with pre-existing untracked directories; report is a new untracked file. Final SHA/diff/checkpoint and dispatch receipt are to be recorded after independent verification.
