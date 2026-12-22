# Scene View teardown — graphics, visibility, and resize race check

OCP: `DIALECTIC-GRID-20261120-SCENE-TEARDOWN-GRAPHICS-VISIBILITY-20261120-8015D9`  
Unique identity: `DG-SV-FU-TEARDOWN-SURFACES-20261120-B`  
Parent: `DIALECTIC-GRID-DG-SV-FU-TEARDOWN-RACES-20261120-792945-B-20261120-D4D123`

## Evidence and scope

HOST-only, static verification. No browser/GPU/npm/network Git; no production implementation or executable lifecycle harness exists in the candidate tree. The candidate contract is explicitly *proposed*, not a production Rust export (candidate `docs/architecture/scene-view-v1-contract.md:3,7-9`). It requires graphic resources to be disposable across context loss, resize, suspension and unmount (`:42-44`). Existing fixture tests only validate data delta staging, not any browser callback or graphics handle (`tests/scene_view_contract.rs:214-259,269-289`). The fixture uses contiguous tick +1 (`:224-225`), while contract `:34-36` simultaneously allows a greater tick and requires resync on gaps. The parent review `docs/reviews/scene-view-teardown-races-followup.md`, section “Explicit event schedules”, defines R4–R9/R13 as **proposed traces**, not passing runtime tests.

## Minimal deterministic surface oracle

State: `mount_generation` (monotone), `surface_generation` (monotone), `surface_id` (opaque allocation), `context_state ∈ {available,lost,disposed}`, `visibility ∈ {shown,hidden}`, current target `size=(width,height,dpr)`, immutable last coherent projection, subscription and epoch identities, live-handle sets. Each RAF/asset/resize/listener callback captures mount and relevant surface generation and its own active ID.

1. **Fence before effects:** reject when unmounted, callback mount generation differs, callback ID inactive, or callback targets obsolete surface generation; reject all draw/allocate/schedule from lost/hidden/disposed states. Resize/visibility listeners may update current local view state only if their listener identity is active.
2. **Invalidate before release:** on context loss or surface replacement, increment surface generation *before* canceling RAF and asset jobs and releasing handles; on unmount increment mount generation before potentially reentrant cleanup. Cancellation does not prevent forced delivery of queued callbacks.
3. **Release exactly once:** maintain per-handle states `live → disposed` and per-observer/listener active flags. Releasing an already disposed handle must have no external effect. Dispose all GPU objects associated with old `surface_id`, even when allocation partially fails; restore creates a new surface identity.
4. **Projection separation:** resize and visibility preserve producer epoch, scene tick and world/rules revisions. Context-loss deltas are either validated and installed offscreen in order, or rejected while awaiting **one** coherent snapshot. No halfway mix; restoration alone must not mark continuity verified. No renderer action calls game/federation authority (contract `:28,34-36,42-44`).
5. **Size provenance:** each allocation, viewport and draw carries the *latest* dimensions and DPR; old size work cannot write a new canvas even when callbacks arrive out of order. Zero-size or invalid DPR suspends allocation until valid dimensions are observed.

## R4–R9/R13 permutations and falsification traces

Use a FIFO fake scheduler that also permits forced delivery of inactive events. For each row permute the indicated same-step order in both directions; assert resource and scene audit-log suffixes after each event.

| Trace | Permutations / forcing | Required results |
|---|---|---|
| R4 context loss + delta + restore | `RAF(g,s0) ↔ lost`; `asset(g,s0) ↔ restore`; `delta A/13 ↔ restore` after installed A/12 | Loss invalidates s0, all s0 handles released once, late RAF/assets inert. If delta accepted while lost it must be contiguous/coherent; else one snapshot and no unverified tick leap. Restore allocates s1 only, authority calls 0. |
| R5 late context-loss | `lost(listener0) → restored(listener1,s1) → forced lost(listener0)`, and old loss delivered before first restore | Late inactive listener0 must not dispose s1 nor change context state; valid active loss must dispose its own current surface exactly once. |
| R6 hidden tab | `hide ↔ RAF`; hidden deltas 13/14 `↔ show`; show `↔ snapshot` | No draw or next RAF while hidden. Show draws coherent latest tick 14 only if both deltas installed; otherwise remains await-snapshot with a single request. No producer revision advanced by visibility. |
| R7 hide/unmount/show | `hide → unmount → forced show/RAF`; force `show ↔ unmount` tie both ways | Any work that runs before unmount may be temporary; after unmount no new subscription, RAF, graphics allocation, draw or projection install. |
| R8 two resizes | `resize 640×480 ↔ queued RAF(s0)`; `resize 320×240 ↔ old observer duplicate` | Final active surface uses 320×240 and current DPR; s0/s1 released at most once; old RAF/duplicate cannot revert dimensions or alter render tick. |
| R9 resize/loss/resize/restore | `resize1 → lost → resize2 → restore`; force all prior RAF/asset/observer callbacks in reverse order; also swap loss/resize1 tie | Latest pending size applied to fresh post-restore sN only; old assets cannot allocate into or attach to sN. Lost-phase resize records desired size without allocating graphics. |
| R13 loss/unmount/late restore | `lost ↔ unmount`; then force `restored(old listener)` | Unmounted generation wins: zero context creation, RAF scheduling, listener addition, draw or resurrection. |

Run each with `delivery_canceled=true`, 2 tie-order variants, and injected faults in allocate/dispose/RAF callback. For R4/R8/R9 enumerate bounded permutations of 3–5 events with generation-tagged handles; log seed and minimized failing trace. These are **proposed acceptance tests**, not executed results.

## Concrete leak/resurrection counterexample

`mount g1 → alloc(surface=S0,texture=T0) → queue asset completion C0 → resize → alloc(S1,T1) → contextlost → dispose(S1,T1) → restored → alloc(S2,T2) → deliver C0`. A naïve completion handler closing over `T0` and checking only “mounted” can upload into a disposed context, or create `T3` and attach it to S2 without ownership registration; subsequent unmount releases T2 but leaks T3. A second pitfall: a cleanup routine replacing the *single global* texture pointer with T1 before disposing T0 permanently loses T0. The required fence is `(mount generation, surface generation, asset request ID)`, and every allocation enters a surface-specific ownership set before any asynchronous visibility.

## Executable acceptance contract (future harness)

- All draws have active `mount_generation` and `surface_generation`, current valid size, `available && shown`, and verified projection; zero draw in hidden/lost/disposed.
- For each allocated graphics handle: exactly one recorded effective disposal by end of replacement/unmount; no live handles owned by obsolete surfaces; zero double disposal. At disposal exceptions, try releasing all remaining handles and report failure.
- Every replacement invalidates old generation before release, and stale callbacks produce **zero** draw/schedule/allocate/projection/resync/authority side effects.
- No resource allocation while context is lost; restore after unmount never re-creates a context. New surface ID is strictly distinct, even if same DOM canvas reused.
- Current dimensions/DPR from latest valid resize win independent of delivery order; invalid/zero dimensions yield suspended rendering without dropping coherent scene data.
- Hidden producer updates either maintain exact contiguous ticks or trigger exactly one resync; renderer cannot fabricate ticks/revisions. For stale callbacks the projection's canonical bytes and tick/revision triple are bit-identical.
- `authorityCall == 0` for every trace and exception path; finite scheduler limit ≤1000 events, no active handles after final unmount.

## Three non-overlapping operator follow-ups

1. **Surface ownership/leak audit:** static oracle for handle registry and partial allocation/disposal exceptions; own a separate review note, no production edits; inspect leak counterexample above and define executable counterexample tests.
2. **Visibility/producer-continuity audit:** R6–R7 with epoch, hidden delta coalescing, RAF freeze and show; reconcile `render_tick > base` ambiguity with +1 fixture; own separate note.
3. **Context restore/resize integration seam:** R4–R5/R8–R9/R13; audit proposed Arcade sprite/UI declarations and map required lifecycle API; own separate note; no browser/GPU.

These three are suggested independent test lanes; dispatch status must be established from separate operator receipts, not this document. No claims of passing dynamic lifecycle tests.
