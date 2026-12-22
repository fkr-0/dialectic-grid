# Scene View R6/R7 — visibility and producer continuity audit

OCP: `DIALECTIC-GRID-DG-SV-VISIBILITY-CONTINUITY-FU-20261120-8015D9-B-20261120-2B9E8D`
Unique review: `DG-SV-VISIBILITY-CONTINUITY-FU-20261120-8015D9-B`
Parent: `DIALECTIC-GRID-20261120-SCENE-TEARDOWN-GRAPHICS-VISIBILITY-20261120-8015D9`

## Evidence boundary

HOST-only static inspection of `docs/reviews/scene-view-teardown-surfaces-check.md`, `docs/reviews/scene-view-teardown-races-followup.md` and `git show agent/dg-scene-view-oracle-20261120`. This is a proposed behavioral acceptance oracle, **not** evidence of executed lifecycle tests, a deployed renderer, or an existing browser/RAF integration. The candidate calls itself a proposed contract and fixture, not a Rust production export (`docs/architecture/scene-view-v1-contract.md:3,7-9` on candidate). No original source changes.

## Resolution of the tick-gap contradiction

The contract says the next delta tick need only be strictly greater than its base (`docs/architecture/scene-view-v1-contract.md:34`), but simultaneously says any missing tick requires a full snapshot (`:36`). The candidate fixture explicitly checks `tick == bt.checked_add(1)` and an exact base tick/world/rules triple (`tests/scene_view_contract.rs:221-230`). It stages edits in a cloned scene, validates all preconditions, and commits only at the end (`:232-259`). This supports the following **testable conservative v1 invariant**, not a claim that the textual contract was already unambiguous:

**Invariant V-C:** For an active subscription and producer epoch E with installed coherent projection P at tick t and revision tuple (w,r), accept delta D only if (1) its epoch/subscription is current; (2) its base triple exactly equals (t,w,r); (3) its next tick equals `checked_add(t,1)` without overflow; and (4) all cell, ordering and revision preconditions pass. Commit the entire new projection atomically. For any stale, missing, invalid, overflowed or out-of-order delta, preserve P byte-for-byte, mark continuity unverified, and issue **at most one outstanding snapshot request per active subscription/generation**. Ignore deltas until a coherent same-lineage snapshot establishes a new base. Hide/show alone never advances tick, world revision or rules revision, and never calls game/federation authority.

The phrase “clients may independently skip visual frames” at contract `:36` means skipping **draws**, not producer deltas. If the producer deliberately emits sparse tick values, the protocol needs an explicit alternative sequencing guarantee and corresponding fixture change; the existing candidate does not justify accepting a 12→14 delta, even if its `base_render_tick=12`. A coherent snapshot at 14 is acceptable because a snapshot establishes a fresh base. A delta at 14 is not.

## State and side-effect oracle

Maintain separate (a) producer lineage `(subscription_id, epoch)`, coherent projection and continuity flag, (b) view `(mount_generation, shown/hidden, active_visibility_listener_id)`, and (c) RAF `(id, active, captured_mount_generation, captured_surface_generation)`. Hiding cancels any pending RAF and prevents drawing or scheduling further RAF; **it does not implicitly unsubscribe or reset the producer epoch**. The application may choose one of two policies while hidden: consume every contiguous, validated producer delta offscreen, or pause intake and require one snapshot on resume. It must never claim continuity from the last rendered frame alone. These alternatives cannot be mixed midstream without explicitly invalidating continuity.

Visibility callbacks must pass active listener and mount-generation fences before mutating visibility or scheduling. Unmount invalidates mount generation first, then unsubscribes, cancels RAF, removes listeners and disposes graphics; forced late callbacks are inert, including no snapshot request. These fences follow the reference oracle in `docs/reviews/scene-view-teardown-races-followup.md` (“Invariant G/C/A” and R6/R7) and `docs/reviews/scene-view-teardown-surfaces-check.md` (“Minimal deterministic surface oracle”, R6/R7). Context-loss, suspension and unmount obligations appear in the candidate contract `docs/architecture/scene-view-v1-contract.md:42-44`; the fixture's atomicity covers data alone, not lifecycle callbacks.

## Hide/show permutation 1 — continuous hidden intake (R6)

Initial: mounted g1, active subscription s1/epoch A, verified P(A,12,w2,r1), shown and RAF r1 queued.

1. `hide(listener1,g1)` **before** delivery of r1: set hidden, cancel r1. Force-delivered r1 must yield zero draw, schedule, allocation or authority call.
2. Deliver A/13 (base 12) and A/14 (base 13) while hidden through active s1; both pass V-C and install atomically. Projection reaches A/14, yet hidden draw count remains zero.
3. `show(listener1,g1)` validates generation/identity, schedules at most one live RAF. Its draw uses coherent A/14 and the current surface/size, not cached A/12.

**Reverse tie ordering:** r1 executes while still shown, then hide; an already completed A/12 draw is allowed, but there can be no draw or next RAF **after** hide. If show races A/14, a coherent A/13 draw may occur before delta delivery; the following RAF may show A/14. No scene tick is synthesized by either draw. Assert exactly one active RAF, not necessarily exactly one total draw.

**Fault variant:** deliver A/14 before A/13 (or omit A/13). Reject it without changing P(A,12), request one snapshot; late A/13 during resync does not silently “heal” the invalid stream. On show, no unverified A/14 draw; rendering may keep the last explicitly marked stale frame or show a suspended placeholder, but must not present it as current.

## Hide/show permutation 2 — paused intake / unmount (R6/R7)

Initial: same g1/s1/A/12. Execute `hide`, then pause/unsubscribe s1 as an explicit policy, queue producer A/13 and A/14 and a stale RAF. No hidden installs occur.

1. `show` **before** `unmount`: visibility resumes within g1, but producer continuity is unverified. Request exactly one coherent snapshot for the newly active lineage; do not apply queued old s1 callbacks or blindly replay 13/14. A valid snapshot (say A/20) can install atomically and enable a fresh RAF, provided unmount has not occurred.
2. `unmount` **before** forced `show` and old RAF: invalidate g1 first. Forced show, stale delta/snapshot and RAF create zero subscription, snapshot request, draw, graphics allocation, install or authority calls. No listener or RAF survives.

**Reverse tie ordering:** show may transiently subscribe/request a snapshot before unmount; cleanup must invalidate and release it exactly once. The audit-log assertion is about zero **post-unmount** effects, not zero pre-unmount effects. Forced completion of a snapshot requested before unmount remains inert.

## Acceptance matrix (proposed, not executed)

| Case | Falsifying stimulus | Required observable |
| --- | --- | --- |
| Hidden RAF | forced canceled RAF after hide | zero hidden draw and no chained RAF |
| Contiguous hidden deltas | A/12→13→14 in order | coherent A/14 installed, zero hidden draw; show may draw 14 |
| Gap / out of order | A/12→14 or A/14→13 | byte-identical previous projection, one resync, no guessed tick |
| Visibility-only | hide/show with no producer data | unchanged (epoch,tick,world,rules); zero authority calls |
| Paused stream | hide causes unsubscribe then show | no continuity assumption, one snapshot, stale s1 inert |
| Unmount race | show↔unmount, force old RAF/delta/snapshot | zero effects after unmount; all handles released once |
| Epoch rotation | old s1/A delta after s2/B snapshot | old callback inert; B snapshot is sole new base |
| Tick overflow | tick MAX then delta with wrap | reject, one resync, no wrap |

Snapshot coalescing scope should be specified as active subscription/generation and reset only on coherent acceptance, lineage replacement, or teardown. Rendering RAF liveness and producer data continuity are independent state dimensions. A static review cannot establish actual behavior until an adapter and deterministic scheduler exist.

## Independent check and open follow-ups

Independent cross-check: candidate `tests/scene_view_contract.rs:224-225` requires exact +1 and `:255-259` performs atomic commit, consistent with conservative V-C; candidate contract `:34-36` remains textually inconsistent. Both previous reviews expressly label R6/R7 traces proposed, not executed. No browser, GPU, npm, network Git, lifecycle test or source edit was performed.

1. **Producer sequence semantics:** decide/document whether every producer event increments by exactly one, including noop presentation events; amend contract text or fixture accordingly, with a falsifying 12→14 case.
2. **Hidden stream policy:** choose continuous offscreen delta intake versus pause-and-snapshot; specify backpressure, bounded queue and epoch replacement behavior in the future adapter.
3. **Lifecycle harness:** implement deterministic fake RAF, producer and visibility listener with forced canceled callbacks; test both tie orderings, stale snapshot, gap, unmount and authority spy without browser/GPU.
