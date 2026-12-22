# Scene View — generation fences and unsubscribe reentrancy check

OCP: `DIALECTIC-GRID-20261120-SCENE-TEARDOWN-GENERATION-REENTRANCY-20261120-644377`  
Parent: `DIALECTIC-GRID-DG-SV-FU-TEARDOWN-RACES-20261120-792945-B-20261120-D4D123`  
Scope: HOST-only static source verification and deterministic executable-in-principle schedule specification. **Not a run test or implementation proof.** Only this review file is owned.

## Verdict and exact candidate evidence

**NOT PROVED (implementation absent).** The candidate explicitly calls its scene-view schema a proposed contract, *not a production Rust export/network format* (`git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`:3,11–13). Its current sources expose world/game/exploration ownership, not a scene-view snapshot/delta producer (same file:7–9). It says context loss, suspension, resize and unmount must cancel frames/subscriptions and release resources (same file:42–44), but specifies no generation token, unsubscribe behavior, idempotence state or executable async race fixture. Candidate `tests/scene_view_contract.rs`:214–231 checks only synchronous delta base/monotonicity, :232–259 stages and installs a Scene, :269–289 tests deterministic fixtures. This is **not** evidence for R1–R3/R10/R14. The parent reports explicitly distinguish proposed schedules from tested behavior in `docs/reviews/scene-view-teardown-races-followup.md` and `docs/reviews/scene-view-lifecycle-ticks.md`.

## Deterministic fake scheduler contract

A single FIFO priority queue holds `(step, insertion_id, event)`. The test owns `mountGen`, `surfaceGen`, `subscriptionId`, `epoch`, `phase` (Detached/AwaitSnapshot/Live/Disposed), resource IDs, and an append-only effects journal. Fake `cancel`/`unsubscribe` removes ownership but **deliberately leaves already queued callbacks deliverable**. A callback is allowed to perform effects only after passing `!disposed && capture.mountGen == active.mountGen`, plus subscription ID/epoch for data events and surface generation for graphics. A stale callback has an **empty journal suffix** (not merely no draw). Every resource owns a one-shot release flag; teardown changes phase to Disposed and increments generation **before** invoking user-supplied cancellation callbacks.

Pseudocode, executable in principle in any host-only test runner:

```text
schedule(step,event): heap.push(step,++sequence,event)
deliver(event):
  start = journal.length
  event.callback()             # force delivery even if handle was canceled
  if event.capturedGeneration != currentGenerationBeforeDelivery:
    assert journal[start:] == []
cleanup():
  if phase == Disposed: return
  phase = Disposed
  activeGeneration += 1        # INVALIDATE FIRST
  for handle in owned.snapshot():
    owned.remove(handle)        # relinquish before invoking foreign API
    releaseOnce(handle)         # may synchronously call event.callback()
  assert owned.empty()
releaseOnce(handle):
  assert releaseCount[handle] == 0
  releaseCount[handle] = 1
  fakeApi.release(handle)
```

`currentGenerationBeforeDelivery` above is sampled at callback entry, and event callbacks never mutate it unless intentionally invoking teardown; assertions classify the *outer* teardown's own authorized cleanup separately from stale nested callbacks. Use a `staleCallbackEffects` subjournal so release calls do not create false failures. A callback already executing when teardown starts must recheck generation after every external/reentrant call and before commit or scheduling; the entry guard alone cannot prevent its post-unmount continuation.

## Five falsification schedules

| Case | Controlled ordering | Required exact assertions |
|---|---|---|
| R1 | mount g1 → queue RAF r1(g1) → unmount g1 → force r1 | `cancelRaf(r1)=1`, `draw/scheduleRaf/allocate` suffix after unmount 0, every g1 resource released exactly once |
| R2 | mount g1, install A/12 → queue delta A/13 and snapshot A/14 with s1/g1 → unmount → deliver snapshot then delta, repeat inverse order | immutable projection bytes/tick/revisions unchanged; zero requestSnapshot, subscribe, draw or DOM write; release s1 exactly once |
| R3 | mount g1 → unmount → unmount → mount g2 → force old g1 RAF/observer/delta | g1 release counts stay 1; g2 resource identities distinct, g2 projection and subscription unchanged; no g1 callback side effect |
| R10 | mount g1/s1 → reconnect to s2 **without changing g1** → deliver s1 delta, then coherent s2 snapshot; repeat order with s1 delivered during s1.unsubscribe | stale s1 rejected by subscription identity, not mount generation alone; only s2 snapshot installs once; s1 release once |
| R14 | mount g1/s1 with RAF, observers, surfaces → unmount; `unsubscribe(s1)` synchronously invokes s1 callback and recursively calls unmount; `dispose(surface)` likewise causes nested callback → unmount again | Disposed/generation fence visible to every nested callback, cleanup visits each owned handle once, no double unsubscribe/dispose, no resurrection or reentrant scheduling |

For each case run same-step permutations (callback first and teardown first) with insertion order as tie-breaker. A callback that *fully completes before teardown* may have legitimate pre-teardown effects; assert no post-invalidation continuation. Drain until queue empty, cap at 1,000 deliveries, fail if callbacks keep rescheduling. Compare journals and projection snapshots before/after each forced late event, not just final state.

## Reentrancy pitfalls / unproved assumptions

1. **Entry-only fence is insufficient** when a current callback synchronously calls `unsubscribe` or an external subscriber that unmounts. Recheck generation after return, before state install and before next RAF/asset allocation.
2. `unsubscribe(s1)` may synchronously deliver an event. Invalidate the token/retire s1 *before* calling it; otherwise R10 can install a stale delta even though g1 remains active.
3. Mark each handle released and remove from owned set before invoking release, so nested unmount cannot release it again. Exceptions from release must not skip later owned handles; collect failures after exhausting cleanup.
4. A second unmount must not advance generation again or cancel resources belonging to a subsequently mounted g2 instance. Generation must be monotone and non-reused even if a DOM element is reused.
5. Late snapshot callbacks must be fenced by generation, subscription and epoch, and never clear an outstanding request belonging to another generation.
6. The contract does not specify whether unsubscribe callbacks are synchronous, whether production producer has subscription IDs, nor whether mount identity survives component reuse. These are **test assumptions**, not facts established by candidate code.
7. Candidate contract :34 allows tick > base while :36 demands resync on gaps; candidate fixture :224–230 enforces exactly +1. Resolve this separate tick contradiction before accepting R2/R10 delta results.
8. The static evidence cannot establish `authorityCall=0` for a future adapter; a throwing spy is required in the eventual harness.

## Acceptance status

- Candidate static contract and fixture inspected: **yes** (exact `git show` line evidence above).
- Deterministic R1/R2/R3/R10/R14 schedules and expected assertions specified: **yes**, not executed.
- Actual generation-token fences and exactly-once teardown observed: **no**; no candidate lifecycle implementation exists.
- Browser/GPU/npm/network Git/deploy, original source changes: **none**.
- Next verifiable gate: isolated host fake scheduler with explicit reentrant unsubscribe and release exceptions; then compare against a real renderer adapter once it exists.
