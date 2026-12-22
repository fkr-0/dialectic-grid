# R8/R9 size–DPR lifecycle precedence — HOST static falsification

OCP: `DIALECTIC-GRID-DG-SV-RESTORE-R8-R9-DPR-20261120-20261120-F8E1E2`  
Unique identity: `DG-SV-RESTORE-R8-R9-DPR-FU-20261120-B`  
Parent: `DIALECTIC-GRID-DG-SV-RESTORE-RESIZE-SEAM-FU-20261120-8015D9-C-20261120-8C826B`  
Baseline: `25b4265`; inspected candidate: `agent/dg-scene-view-oracle-20261120` (`c91888f` per parent audit).

## Verdict / limits

**Not proven implemented; an adapter is missing.** Candidate `docs/architecture/scene-view-v1-contract.md:3,7-9,40-44,53` describes a proposed read-only consumer, not a Rust export, resize observer, canvas lifecycle or browser adapter. Candidate branch file inventory shows only its contract, fixtures and `tests/scene_view_contract.rs` for this seam; fixtures validate scene data rather than R8/R9 callbacks (parent `docs/reviews/scene-view-restore-resize-seam-fu.md`, “Verdict” and “Required adapter boundary”). Thus below is an **independent normative/falsification model**, not an observed defect or passing test. Source checked locally via read-only `git show`/`git ls-tree`; no browser, GPU, npm, network Git, deployment or dynamic tests.

The candidate renders world coordinates and viewport independently of device pixels (`docs/architecture/scene-view-v1-contract.md:18-28`); visuals are disposable non-authoritative derivatives and must survive context loss/resize/unmount safely (`:34-36,42-44`). Existing race specification requests newest dimensions and DPR, invalid-size suspension and zero lost-phase allocations (`docs/reviews/scene-view-teardown-surfaces-check.md:13-18,31-35`; `docs/reviews/scene-view-teardown-races-followup.md:53-58`). These requirements do **not** establish how the browser reports event freshness.

## Required state and precedence

Per mount maintain `M=(mountGeneration, activeObserverId, contextState, surfaceGeneration, surfaceId, visible, desiredSize, appliedSize, projection)`. `desiredSize` is either an accepted `SizeRecord(seq, cssW, cssH, dpr, pixelW, pixelH, provenance)`, or a non-renderable pending record with its own sequence and invalidity reason. `seq` must represent **measurement/order of intent at source**, not delivery order. A delivered old observer entry cannot become newest merely by receiving a fresh local counter. Re-measure the **current** element rect and DPR on delivery, or use a producer-assigned monotone measurement token; otherwise two out-of-order notifications are indistinguishable. On DPR-only change, a new measurement is required even without element resize; ResizeObserver alone does not guarantee a DPR event. DPR values are sampled and validated with the same record as the CSS rect.

Use finite `cssW/cssH > 0`, finite `dpr > 0`, finite bounded `pixelW=round(cssW*dpr)`, `pixelH=round(cssH*dpr)` with both integers >=1 and within implementation canvas/texture limits. Reject overflow/nonfinite or unrepresentable backing values **before** allocation; record why suspended. This is an acceptance proposal, not a platform-guaranteed rounding formula (choose and specify one rounding policy consistently). A zero CSS axis **supersedes** an older valid tuple as desired state and suspends drawing; “latest valid tuple” must not resurrect an older nonzero allocation when the actual element is zero. Invalid DPR likewise suspends until an explicitly fresh valid sample; preserving last valid DPR for diagnostics is not permission to allocate with it. CSS dimensions and backing pixels must never be conflated: CSS layout `cssW×cssH`, backing store `pixelW×pixelH`, viewport and draw transform derived from exactly one accepted record. Mutating canvas `width/height` may reset 2D transform/state; rebuild transform/style/cache against the same size record before drawing.

Precedence (highest first): `unmounted/fenced mount` > `context lost/fenced surface` > `newest current size measurement` > `older observer/RAF/asset callbacks`. Visibility additionally suppresses draw but does not authorize graphics work. Candidate `:28,34-36,42-44` prohibits graphics lifecycle events changing source tick, world/rules revision, epoch or authority. Loss-phase resize changes desired metadata only; old surface handles cannot become owners of new surface allocations. Restore allocates a *new identity* only after current size validation, establishes backing/CSS/transform atomically before first draw, and does not on its own assert projection continuity.

## Explicit transition table

| Event / guard | Desired state | Graphics effects | Required observable assertion |
|---|---|---|---|
| New source measurement `q>seq`, valid, context available, shown | Set tuple q; invalidate prior size/RAF generation | Retire old surface-owned derived handles; install CSS/backing/viewport/transform q, then draw | All committed pixel and CSS values share q; old callbacks inert |
| Duplicate/stale measurement `q<=seq` (including from old observer) | No mutation | **Zero** allocation, resize, draw, RAF or disposal | Current tuple and surface identity unchanged |
| Zero CSS width or height at newest q | Mark q non-renderable | Fence pending draw; release/suspend size-derived resources, **zero new allocation** | No fallback drawing at preceding valid size |
| Nonfinite, zero, negative DPR or pixel overflow at newest q | Mark q non-renderable | Fence pending draw; **zero new allocation** | Invalid DPR not silently coerced to 1/old DPR |
| DPR-only fresh q with unchanged CSS | Replace complete tuple q | Recompute backing and transform from q; invalidate earlier work | CSS invariant; backing can change; no source tick edit |
| Context lost | Preserve desired q; mark lost, increment surface generation *before* cleanup | Cancel RAF/asset work; dispose old surface handles once | No allocation/draw during loss |
| Fresh q while lost | Advance desired q, including non-renderable state | **Zero graphics allocation**, no new surface | Only metadata changes; projection preserved |
| Context restored while mounted | Re-sample latest CSS+DPR, validate and set fresh q; new surface identity | If valid, build backing+transform then first draw; otherwise remain suspended | No stale pre-loss size applied; no old asset attached |
| Late pre-loss/resize RAF or asset after restore | No mutation | **Zero** draw/allocate/schedule/attach | Old mount/surface/request token rejected |
| Unmount / later stale observer or restore | Fence mount before disconnect/dispose | Release owned handles once; subsequent callbacks zero effects | No surface resurrection or producer mutation |

“Zero allocation” counts creation of GPU/canvas backing/texture resources, not merely visible draws. Explicitly distinguish setting a canvas backing dimension (potential allocation/reset) from recording a desired value.

## Eight adversarial event schedules (proposed, **not run**)

Each schedule uses a deterministic fake event queue permitting forced delivery after cancellation/disconnection. `obs(q)` means provenance-tagged source measurement, `deliver` is callback invocation. For each, assert `authorityCall=0`, stable source projection/epoch/tick/revisions, and no unowned live handle; compare state and side-effect log immediately before/after stale deliveries.

1. **R8 reverse observer:** `mount; obs(q1,640×480,1); obs(q2,320×240,1); deliver(q2); deliver(q1); deliver(q1 duplicate)`. Final CSS 320×240, backing 320×240, q2 authoritative; latter two deliveries have empty effect-log suffix. A callback-local sequence counter would wrongly accept q1.
2. **R8 old RAF against changed DPR:** `obs(q1,640×480,1); queue RAF(s1,q1); obs(q2,320×240,2); install q2; force RAF(s1,q1)`. Final CSS 320×240, backing 640×480, transform scale 2; old RAF must not draw or queue another RAF. Surface s1 handles disposed effectively once.
3. **R8 DPR-only:** `obs(q1,320×240,1); DPR changes to 1.5 without element rect change; sample q2; deliver old ResizeObserver(q1)`. Final CSS 320×240, backing 480×360, transform consistent with q2. Without an explicit DPR-change sample, this remains an unresolved integration seam, not a proven browser callback behavior.
4. **R8 zero outranks old valid:** `obs(q1,640×480,1); obs(q2,0×480,1); deliver(q2); force q1 and old RAF`. Desired q2 is suspended, no allocation/draw after zero and no reversion to q1. Projection bytes unchanged. Subsequent q3 valid may resume.
5. **R8 DPR poison / overflow:** `obs(q1,320×240,1); obs(q2,320×240,NaN); force old q1; obs(q3,320×240,+Infinity); obs(q4,320×240,-1); obs(q5,MAX×MAX,1e308)`. All newest q2–q5 non-renderable; zero new allocation, no fallback to q1. Additional q6 finite positive bounded value required for resume.
6. **R9 loss-phase desired precedence:** `obs(q1,640×480,1); queue asset/RAF(s1); contextlost; obs(q2,320×240,2); deliver(q2) while lost; contextrestored; force old asset/RAF(s1)`. No lost-phase allocations; new s2 is distinct, CSS 320×240/backing 640×480 applied before first draw; old completions cannot attach/allocate.
7. **R9 loss/resize tie and stale observer:** Run both `obs(q1)→lost` and `lost→obs(q1)`, then current `q2(200×100,1.25)` during loss, restore, forced old q1 delivery. Final sN uses q2 or later restore remeasurement, CSS 200×100/backing 250×125; if q1 callback arrives after restore its old identity/source sequence cannot rewind q2.
8. **R9 invalid-at-restore + reentrant cleanup:** `q1 valid; lost; q2 zero or DPR NaN; restore; dispose(old handle) synchronously invokes old observer/RAF; q3 valid after restore; unmount; force stale restore/observer`. Restore at q2 allocates nothing; q3 alone permits fresh allocation; dispose exceptions still attempt all owned handles, no post-unmount allocation/RAF. Repeat with disposal throwing and q3 resize racing unmount.

## Ownership and falsification assertions

- Every created handle is registered to exactly one `surfaceId` before it becomes callback-visible. On replacement, loss or unmount, the owning surface's handles transition `live→disposed` with exactly one *effective* release each; no live old-surface handle or cross-surface adoption, even if an allocation/cleanup throws.
- Increment/fence surface generation **before** cancellation, canvas backing mutation and disposal; increment/fence mount before unmount cleanup. A canceled callback may still be force-delivered and must leave a zero-effect suffix.
- `allocatedDuringLost == 0`; `allocatedAtInvalidOrZeroSize == 0`; `allocatedAfterUnmount == 0`; `drawAtInvalidSize == 0`. Restoration with q invalid does not allocate; once valid, first draw occurs only after CSS/backing/viewport/transform agree.
- `sizeCommit(q)` is atomic for observable graphics: `canvasCss=q.css`, `backing=q.pixels`, `viewport=q`, `transform=q.dpr` or no draw. If backing reassignment resets state, reinitialize before draw. All callbacks test both mount/surface generation and desired-size sequence.
- `projectionBefore == projectionAfter`, `epoch/tick/worldRevision/rulesRevision` unchanged for pure resize/DPR/loss/restore; `authorityCall == 0`. A snapshot request is allowed only for *independently uncertain producer continuity*, not to manufacture a tick after resize (`docs/architecture/scene-view-v1-contract.md:28,34-36,44`).
- A fake harness should enumerate two tie orders, forced canceled callback delivery, allocation/disposal failures, bounded queue ≤1000, record seed/minimal counterexample. These are prospective acceptance criteria, **not executed tests**.

## Outstanding seams / independent follow-ups

1. **Measurement freshness:** specify observer entry provenance vs live remeasurement, generation ownership, and DPR-only notification strategy. Browser's observable ResizeObserver delivery order is not a logical version oracle; future adapter must choose a policy and fake it deterministically.
2. **Pixel budget and invalidity:** choose round/floor/ceil, minimum 1 pixel, upper limit, and overflow handling; require a single conversion function shared by backing and viewport.
3. **Surface replacement partial failures:** prove exactly-once handle ownership across canvas width/height reset, resize abort, disposal exception, and restore while the latest size is invalid. Requires adapter/harness that does not yet exist.

No production source, original contract or runtime browser/GPU state was modified. No dynamic acceptance claim is made.
