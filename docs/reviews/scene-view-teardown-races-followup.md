# Scene View — deterministic asynchronous teardown race oracle

OCP: `DIALECTIC-GRID-DG-SV-FU-TEARDOWN-RACES-20261120-792945-B-20261120-D4D123`  
Parent: `DIALECTIC-GRID-20261120-SCENE-VIEW-LIFECYCLE-TICKS-E63A20-20261120-792945`  
Scope: HOST-only design and review. **Not an executed browser test or production implementation.** Original sources and candidate branch are read-only.

## Grounded boundary and outstanding contradiction

- `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`, lines 3, 7–9: proposed presentation schema only, no production export or Arcade adapter; world/game/exploration remain authoritative.
- Same file lines 28, 34–36: presentation tick is producer-local; delta text allows any strictly greater tick while demanding resync on a missing gap. **Resolve contradiction** before delta acceptance: fixture currently implements contiguous +1.
- Same file lines 42–44: renderer is non-authoritative; context loss, resize, suspension and unmount must cancel callbacks, discard derived graphics resources and resync on uncertain continuity.
- `git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs`, lines 214–231: exact triple base match and checked tick +1; lines 232–259: clone/validate/atomic install, no partial mutation; lines 269–289: fixture determinism checks.
- `docs/reviews/scene-view-lifecycle-ticks.md`, sections “Deterministic state-machine oracle” and “Risks”: preexisting race coverage is descriptive, not executable. Its reported 4 passing `scene_view_contract` tests do **not** exercise RAF or mount/unmount races.
- Candidate `src/scene_view.rs` does not exist (git-show path failure). This is a future adapter behavioral oracle, not proof of present cleanup.

## Fake scheduler and reference model

Use one deterministic scheduler with monotone integer *steps* (never wall-clock time), a FIFO insertion index for ties, and explicit event delivery under test control:

```text
queue = PriorityQueue<(step, insertion_id, Event)>
Event =
  Raf(id, capture_generation, capture_surface_generation)
  | ProducerDelta(subscription_id, generation, epoch, delta)
  | ProducerSnapshot(subscription_id, generation, epoch, snapshot)
  | Resize(observer_id, generation, width, height)
  | ContextLost(listener_id, generation)
  | ContextRestored(listener_id, generation)
  | Visibility(listener_id, generation, hidden)
  | AssetLoaded(request_id, generation, surface_generation)
  | Unmount(generation)
```

Fake APIs allocate monotonically increasing opaque IDs. Cancellation/unsubscribe/removal marks an ID inactive but **does not delete already queued events**: harness may force-deliver a canceled event to model a queued browser/producer callback. Every side effect enters an append-only audit log: `draw`, `scheduleRaf`, `cancelRaf`, `subscribe`, `unsubscribe`, `requestSnapshot`, `allocateSurface`, `disposeSurface`, `listenerAdd/remove`, `observerObserve/disconnect`, `authorityCall`, `installProjection`. Assertions inspect log suffixes and owned resource sets.

Reference state: `Detached | AwaitSnapshot | Live | Suspended | ContextLost | Disposed`; `mount_generation` increments **before** any teardown can synchronously invoke callbacks; `surface_generation` increments on resize/context loss/recreation; `subscription_id` and `epoch` identify producer lineage. Each async closure captures all identity dimensions it needs. On callback entry, reject if `disposed`, generation mismatch, inactive subscription/listener/observer, incompatible state, obsolete surface or epoch mismatch **before any mutation or scheduling**. A new mount allocates a fresh generation even when reusing the same DOM node.

**Invariant G (generation fence):** a callback with captured generation unequal to current active generation causes zero observable effects, including no next RAF, snapshot request, texture allocation, DOM write or authority invocation. A current-generation callback tied to obsolete surface generation may update neither pixels nor graphics handles; data callbacks can install coherent projection only if subscription/epoch/state permit.

**Invariant C (cleanup):** transition to disposed/invalidate generation first; then unsubscribe producer, cancel outstanding RAF/timers, disconnect observer, remove listeners, dispose each graphics allocation once, clear semantic/focus subscriptions. Teardown invoked twice has the same resource state and log counts as once. Cleanup may encounter reentrant callbacks; they must see the invalid generation. Resource identity, not a global boolean, determines exactly-once disposal.

**Invariant A (authority):** `authorityCall` count must remain **zero** across all scheduler permutations, including exceptions, replay and context restore. Scene projection and presentation tick may change only by coherent snapshot or validated delta. Rendering, resize, visibility and context events never increment game/exploration/world/rules revisions.

**Invariant R (resync):** at most one outstanding `requestSnapshot` per active mount generation and producer lineage; reject deltas while awaiting full replacement. Failed, stale or malformed snapshots do not clear outstanding state. Successful coherent snapshot clears pending and establishes epoch. A new generation may independently request one snapshot.

## Explicit event schedules (deliver every pending event, even canceled ones)

| ID | Fake sequence | Required assertion |
|---|---|---|
| R1 | mount g1; queue RAF r1; unmount; forcibly deliver r1 | zero draw/next RAF/alloc after unmount; canceled r1, all owned handles disposed |
| R2 | mount g1; install A/12; queue delta A/13 and snapshot A/14; unmount; deliver both | no projection or tick mutation; zero resync from late callbacks; no resurrection |
| R3 | mount g1; unmount; unmount; remount g2; deliver late g1 RAF, observer, delta | g1 cleanup exactly once, no effect on g2; g2 ID/resource sets disjoint |
| R4 | mount; install A/12; context lost; force old RAF and asset completion; delta A/13; context restored | old graphics never touched; context restore creates new surface generation; request one snapshot if continuity uncertain; no authority call |
| R5 | mount; context lost; context restored; late `contextlost` event from removed old listener | obsolete listener ignored; restored surface not disposed by stale event |
| R6 | mount; install A/12; hide; deliver hidden RAF; queue A/13 and A/14 while hidden; show | no hidden draw; if deltas validated while hidden, show latest coherent projection; otherwise one snapshot, no unverified tick leap |
| R7 | mount; hide; unmount; queued show and RAF delivered | no RAF, no subscriptions/resources recreated |
| R8 | mount; resize (640,480); resize (320,240); deliver old-size RAF and observer duplicate | only newest buffer/viewport; each replaced surface disposed once; scene tick unchanged |
| R9 | mount; resize; context lost; resize; context restored; deliver all old asset/RAF callbacks | latest size and latest surface generation only, no stale allocation or stale draw |
| R10 | mount; subscription s1; reconnect s2; late s1 delta; s2 coherent snapshot | s1 ignored even under same mount generation; s2 snapshot installs once |
| R11 | mount; A/12; reject gap 12→14; queue A/13 while resync pending; coherent A/20 snapshot | neither delta installed, one outstanding resync, snapshot atomically replaces |
| R12 | mount; A/MAX; delta MAX→0; unmount; queued resync completion | overflow rejected; no counter wrap, no late mutation |
| R13 | mount; A/12; context lost; unmount; late context restored | no new canvas context, no listener registration, no draw |
| R14 | mount; callback starts, synchronously triggers unmount during unsubscribe/dispose | teardown completes once, reentrant callback observes invalid generation, resource ownership empty |

Test every R1–R14 with two equal-time insertion orderings where callbacks and teardown compete. For selected R2/R4/R8/R10/R14, enumerate bounded permutations and seed a reproducible pseudorandom interleaving generator; print seed and minimized event trace on failure. Never rely on real timers, GPU, browser or npm.

## Acceptance assertions

1. All schedules terminate in bounded events (e.g. ≤1000); no callback recursively schedules itself after disposal/suspension; no pending active handles when disposed.
2. For every allocated RAF, observer, subscription, listener and surface handle, record exactly one effective cancellation/removal/disposal; no double release and no leaked live handle. Duplicate cleanup may be called but must not double-call external APIs.
3. Capture immutable pre-event projection bytes plus tick/revision triples; rejected and late events preserve them exactly. Successful snapshot/contiguous delta installs atomically.
4. Every draw uses current mount + surface generation; no draw during hidden, lost or disposed state. Resize retains scene data, changes only viewport/buffer derivations.
5. Snapshot request coalescing is per active generation; epoch switch invalidates old subscription callbacks. Old epochs cannot rewind live projection.
6. No gameplay or governance authority invocation is reachable from this renderer/test harness; test with a spy that throws on any authority API call.
7. Exceptions in allocate/draw/unsubscribe/dispose are injected independently: teardown remains idempotent and releases remaining handles; any uncaught exception is an explicit failure, not a silently suppressed assertion.
8. Distinguish required design constraints from observed implementation: this document alone does not claim an adapter exists or tests have run.

## Three non-overlapping follow-up verification lanes

1. **Generation and reentrancy**: formalize fake scheduler and run R1–R3, R10, R14, including unsubscribe-immediately-calls-back.
2. **Graphics and visibility**: independently falsify context/surface generation, hidden-tab and resize sequences R4–R9, R13.
3. **Projection and authority**: test R11–R12, epoch/revision consistency, resync coalescing and `authorityCall=0` under all rejection paths.

These are review/fixture proposals, not licenses to modify source, run browser/GPU/npm or change Git state.
