# R14 — nested teardown, synchronous disposal, exception fault injection

- OCP: `DIALECTIC-GRID-DG-SV-GENERATION-R14-20261120-20261120-405FD5`
- Unique: `DG-SV-GENERATION-R14-20261120-644377`
- Parent: `DIALECTIC-GRID-20261120-SCENE-TEARDOWN-GENERATION-REENTRANCY-20261120-644377`
- Source candidate: `agent/dg-scene-view-oracle-20261120` = `c91888f2bbf5e7d4014dd8a95c8484d4a5031c7f`
- Scope: **host-only specification**, no original source edits, no browser, GPU, npm, network Git or deployment.
- Verdict: **UNPROVED / NOT EXECUTED.** No scene-view lifecycle implementation exists in the inspected candidate. All assertions below are future harness acceptance criteria, not observed successes.

## Exact source observations

Use `git show agent/dg-scene-view-oracle-20261120:<path> | nl -ba` to reproduce these candidate line numbers.

| Evidence | Candidate lines | Consequence |
|---|---|---|
| `docs/architecture/scene-view-v1-contract.md` | 3, 7–9, 11–13 | A proposed fixture contract only; world/game/exploration are authoritative, no implemented scene-view producer or Arcade adapter. |
| Same contract | 28, 34, 36 | Producer-local render tick; `tick > base` wording conflicts with resync on skipped ticks. No assumption about coalesced deltas is safe. |
| Same contract | 42–44 | Graphics/UI are non-authoritative consumers; context loss, resize, suspension and unmount should release disposable resources. No release algorithm is defined. |
| `tests/scene_view_contract.rs` | 214–231 | Synchronous delta validation checks exact base tuple and contiguous `checked_add(1)`, not async callbacks. |
| Same fixture test | 232–259 | Staged scene clone and atomic commit, not subscription disposal or teardown. |

Predecessor documents examined: `docs/reviews/scene-view-teardown-generation-check.md`, `scene-view-teardown-races-followup.md`, `scene-view-lifecycle-ticks.md`. Their passing fixture reports are not R14 tests.

## Executable-in-principle deterministic scheduler

One explicit, single-threaded event loop with ordered key `(logical_step, enqueue_serial)`; all IDs opaque, monotonically allocated and never recycled. Do not use real time, renderer/GPU, browser or npm. The harness controls *both* delivery of queued canceled callbacks and synchronous callbacks made by fake foreign APIs.

```text
State:
  phase = Detached | Live | Disposing | Disposed
  mountGen: uint64                   # never reused across remount
  subGen, surfaceGen: uint64
  owned: Map<HandleId, {kind, state: owned|retired, releaseAttempts}>
  queue: priority_queue(step, serial, closure)
  effects: append-only tuples (event, id, capture, phase)
  failures: ordered list (handle, exception)
  activeCallbacks: stack of captured {mountGen, subGen?, surfaceGen?}

mount():
  assert phase in {Detached, Disposed}
  mountGen += 1; phase = Live; allocate fresh IDs
callback(capture, action):
  if phase != Live or capture.mountGen != mountGen: return
  if capture.subGen exists and capture.subGen != subGen: return
  if capture.surfaceGen exists and capture.surfaceGen != surfaceGen: return
  action()                             # may synchronously call teardown
  RECHECK all above before each following mutation, allocation or enqueue
unmount():
  if phase in {Disposing, Disposed, Detached}: return
  phase = Disposing                    # invalidated before any foreign call
  mountGen += 1; subGen += 1; surfaceGen += 1
  snapshot = ordered list of owned IDs # stable allocation order
  for id in snapshot:
    if owned[id].state != owned: continue
    owned[id].state = retired          # retire BEFORE foreign API entry
    owned[id].releaseAttempts += 1
    try: fakeRelease(id)               # may invoke callback/unmount or throw
    catch err: failures.push(id,err)   # continue with every other handle
  phase = Disposed                     # finally, even with exceptions
  if failures: report AggregateCleanupError(failures) AFTER draining
fakeRelease(id):
  effects.append((releaseAttempt,id))
  if configuredSyncCallback[id]: deliverSync(configuredSyncCallback[id])
  if configuredNestedUnmount[id]: unmount()
  if configuredException[id]: throw configuredException[id]
deliverQueuedCanceled(event):
  # deliberately deliver even if handle retired
  invoke event closure without assuming cancellation suppresses execution
```

**Important accounting:** `releaseAttempts == 1` proves one external API invocation, not successful release. Track separately `releaseSucceeded` and `resourceActuallyFreed`; if a fake API throws *before freeing*, no generic client can prove physical release without a recovery/compensation contract. Thus the exact claim is **at-most-once release attempt** plus every resource retired, and exactly-one *successful* free only where fake APIs either complete or throw after freeing. An exception-before-free schedule must be reported as unresolved leak and must not be falsely green. Decide whether rejected second free is idempotently retryable before adding retries.

Teardown must be exception-safe if a failed cleanup does not preempt later handles: `finally` drives all handles to retired and phase Disposed. If reporting throws, ensure state already finalized. A callback that has entered before invalidation may already have valid pre-teardown effects; it may have **no subsequent post-invalidation effects**. No callback may resurrect a subscription, request snapshot, install projection, enqueue RAF or draw after invalidation. Teardown's own audit entries (`releaseAttempt`) are distinguished from stale *callback* effects.

## R14 fault matrix (each run starts with fresh IDs and journal)

Construct g1 subscription s1, RAF r1, observer o1, event listener l1, surface p1, and semantic subscription a1. Run every row twice: teardown at equal logical time before vs after a previously queued callback. For same-step choices, tie-break strictly by enqueue serial. Force-deliver all canceled events after unmount, max 1,000 deliveries and max reentrant stack depth 32.

| Case | Injection in `unmount()` | Required oracle |
|---|---|---|
| R14.1 | `unsubscribe(s1)` synchronously calls s1 delta then recursively `unmount()` | Nested unmount no-ops; callback sees invalid g1/subGen; every owned ID gets exactly one release attempt; zero stale callback effects. |
| R14.2 | `dispose(p1)` invokes context-lost callback then nested `unmount()` | No new surface/RAF, no double p1 disposal; remaining handles still retired. |
| R14.3 | s1 callback enters while Live, calls foreign hook that unmounts, then tries snapshot install and RAF enqueue | Mandatory *post-hook* generation recheck blocks both mutations. Entry-only fencing fails (negative control). |
| R14.4 | unsubscribe s1 throws **after** its synchronous callback; p1 disposal succeeds | All later handles still attempted once; aggregate includes s1; no stale effect. |
| R14.5 | p1 disposal throws **before** free; remaining releases succeed | At-most-once attempt holds; explicit unresolved p1 physical leak, NOT exactly-once success. |
| R14.6 | s1 and p1 independently throw, with distinct exception types and insertion orders | Two failures retained deterministically; no exception short-circuits cleanup or overwrites first error. |
| R14.7 | s1 and p1 throw **after** successful free | Each API attempt once and physical free once; aggregate failure still surfaced; no duplicate retry. |
| R14.8 | unmount twice then mount g2 reusing DOM node; force old g1 closures | Old handles never touched again, g2 IDs disjoint, old callbacks neither mutate g2 nor cancel g2 handles. |
| R14.9 | callback queues another callback before triggering teardown; force queued child after teardown | Only pre-invalidation enqueue allowed; child has zero effects, bounded drain. |
| R14.10 | nested teardown invoked while iterating owned handles and callback attempts `subscribe()` | No subscription resurrection; original snapshot stable; one release attempt per originally owned ID. |

Assertions after each event: compare immutable projection hash, scene tick and world/rules revision; assert `authorityCall == 0` with throwing authority spy; record exact effects suffix; verify no active handles in owned registry after disposal, no more than one external release per ID, no post-invalidation callback effects, no queue rescheduling after disposal. Explicitly whitelist only teardown-origin release/error records. For exceptions, never equate `retired` with successfully freed.

## Unsupported assumptions and necessary future implementation

1. No production `mount`/`unmount` or subscription/RAF/surface abstraction is present in candidate. Cannot run tests against an adapter that does not exist.
2. Foreign `unsubscribe`/`dispose` synchronous callbacks and exception timing are *fault-injection assumptions*, not documented behavior of a concrete provider.
3. A thrown API may or may not have completed physical cleanup; exactly-once successful free needs an API-specific completion oracle or compensating recovery policy.
4. Single-thread scheduler proves deterministic reentrancy only, not simultaneous multi-thread races; production must define thread affinity or atomic state transition.
5. Capture identity may need scene epoch and subscription generation independently of mount generation (R10); surface generation likewise independent.
6. `render_tick > base` versus `base+1` remains unresolved between contract and fixture; separate from teardown proof.
7. External resources may fail acquisition half-way; this specification does not prove partial-mount rollback unless additional fault cases cover allocation exceptions.

## Three distinct canonical follow-up operator prompts (proposals, not dispatch receipts)

These prompts are independently actionable only if admitted through the canonical operator. All remain **HOST ONLY**, no original source edits, browser/GPU/npm/network Git/deploy/repository Git mutation. Preserve this report's path ownership; child reports must own distinct new review documents only upon explicit workflow admission.

1. `DG-SV-R14-FU-UNSUB-NESTED-20261120-A`: independently formalize synchronous unsubscribe callback + nested unmount with entry-vs-post-hook generation fencing, cases R14.1/R14.3/R14.9/R14.10. Deliver a deterministic step trace, negative control, assertions and exact candidate git-show citations; distinguish unrun tests from execution. No shared report edits.
2. `DG-SV-R14-FU-DISPOSE-FAULTS-20261120-B`: independently model disposal callback and throw-before/throw-after-free conditions (R14.2/R14.5/R14.7), separate release attempts/physical frees/retired ownership, find any impossible exactly-once claim. Deliver truth table, minimal fake API oracle and lines. No shared report edits.
3. `DG-SV-R14-FU-MULTIEXCEPTION-20261120-C`: independently audit multi-exception aggregation, reentrant cleanup, remount identity (R14.4/R14.6/R14.8), enumerate same-time permutations and bounded drain. Deliver reproducible test design with exception ordering and candidate citations. No shared report edits.

**Dispatch status:** operator receipt must be recorded separately; this document does not assert that any follow-up has been sent.

## Verification status

- Static candidate contract and fixture lines verified with read-only `git show` and `nl -ba`.
- Three predecessor reports read.
- Deterministic fake schedule and fault matrix **specified only**.
- Actual adapter/harness execution: **not performed** (implementation absent, execution forbidden beyond read-only host evidence).
