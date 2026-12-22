# Scene View v1 — lifecycle and tick-continuity falsification

OCP: `DIALECTIC-GRID-20261120-SCENE-VIEW-LIFECYCLE-TICKS-E63A20-20261120-792945`  
Candidate: `agent/dg-scene-view-oracle-20261120`; host-only, read-only source investigation. No production implementation is inferred.

## Evidence and exact observations

- `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`, lines 28, 34–36: tick is producer-local presentation sequence; delta admits `render_tick > base_render_tick`; every missing tick gap nevertheless requires coherent full-snapshot resync. This is ambiguous for coalesced deltas.
- Same contract, lines 42–44: presentation cannot confer gameplay authority; context loss, resize, suspension and unmount must cancel/release disposable resources and request snapshots when continuity is uncertain.
- `git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs`, lines 214–231: fixture oracle enforces `tick == base.checked_add(1)`, exact triple base equality and nondecreasing revisions. Lines 232–260: staged transaction; no partial install. Lines 273–300: fixture tests include atomic stale/gap rejection. Thus oracle chooses *contiguous* semantics, unlike the broad contract inequality.
- `/home/user/code/arcade-runtime/src/sprites.d.ts`: sprite manifest/frame geometry/draw exports only; `src/ui.d.ts`: focus/accessibility/theme/canvas exports only. Neither exposes scene delta ingestion, monotone tick tracking, context lifecycle, authoritative world rules, or cleanup guarantees. These are adapter obligations, not type-level proven capabilities.

Exact test command:
```text
cargo test --manifest-path /home/user/.ws-bridge/worktrees/dialectic-grid-28552954/Cargo.toml --test scene_view_contract
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.28s
     Running tests/scene_view_contract.rs (.../scene_view_contract-6db20f5142b83162)
running 4 tests
test accepted_edit_changes_only_projection_not_game_authority ... ok
test atomic_failures_leave_all_scene_and_graphics_free_fields_unchanged ... ok
test all_canonical_fixtures_are_deterministic_and_expectations_hold ... ok
test world_extent_and_district_seams_are_not_truncated_to_a_viewport ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Critical contradiction and proposed resolution

Take installed snapshot `(epoch=A,tick=12,world=2,rules=1)`, then delta `base=12,tick=14,world=2,rules=1,changes=[]`. Literal line 34 accepts (`14>12`); line 36 treats tick 13 as missing, demands resync; oracle line 225 rejects. These are not equivalent protocols.

**Recommended v1 invariant:** for each accepted delta `new_tick = checked_add(old_tick,1)` and its base triple exactly equals installed triple. Producer can coalesce *visual frames*, not transport ticks. If coalescing transport deltas is desired, specify an explicit `covers_through`/contiguous range and complete cumulative before/after preconditions; a merely greater tick does not prove no lost state. Choose one before implementing adapters.

The `u64::MAX` successor is impossible; never wrap to zero. Require a new producer epoch/snapshot (with distinct identity) before counter exhaustion. A snapshot with lower tick is valid only when switching to a new identified epoch; old-epoch callbacks must be suppressed. Revision increases need precise rules: rules revision can jump only if the producer guarantees a coherent complete replacement of rules-dependent projected overlays/status, otherwise resync; world revision must advance +1 with changes as the candidate states. Neither revision is a gameplay permission.

## Deterministic state-machine oracle

States: `Detached`, `AwaitSnapshot(epoch,generation)`, `Live(epoch,generation,tick,world,rules)`, `Suspended`, `Disposed`. Each asynchronous callback captures mount generation; accepting a snapshot/delta requires current generation, current epoch and current subscription. Resync is idempotent (at most one outstanding request per generation) and **never mutates authoritative game state**.

| Event sequence | Expected result |
|---|---|
| mount g1 → snapshot A/12 → unmount g1 → late delta A/13(g1) | Late callback ignored; no drawing, resource resurrection, state/tick update or authority call |
| A/12 → delta base 12→14 → later base 12→13 | Reject first gap and enter AwaitSnapshot; reject later out-of-order delta while awaiting; one resync request |
| A/12 → delta 12→13 accepted → duplicate 12→13 | Duplicate rejected (or safely ignored as duplicate) with no scene mutation; resync policy must distinguish duplicate from actual gap |
| mount → unmount → unmount | No throw; cancellation/unsubscribe/dispose invoked at most once per owned handle; no negative refcounts |
| A/12 → context-lost → delta A/13 → context-restored | Prevent default when applicable; dispose invalid graphics handles; preserve immutable projection only if coherent delta buffering is specified, otherwise resync on restore; never reuse stale graphics objects |
| A/12 → tab hidden → producer ticks 13,14 → visible receives 15 | Stop/reduce RAF, not producer authority; if 13/14 were not installed, reject 15 and request snapshot; if deltas were installed offscreen, render latest coherent projection |
| A/12 → resize canvas twice → stale prior-size RAF | Recreate scaled buffers/viewport derivatives, invalidate old callback generation; retain tick 12 if data intact, no synthetic world edit or mandatory data resync solely for size change |
| A/12 → replayer seeks to prior tick 5 | Require distinct replay epoch and coherent snapshot; reject old-epoch live callbacks, never treat rewind as monotone delta |
| A/12 → rules revision 1→2 tick 13 with no cells | Accept only if complete rules-dependent presentation projection is supplied; otherwise request full snapshot; never authorize governance action |
| A/MAX → delta tick 0, or base MAX→MAX | Reject overflow/non-increase; new epoch + full snapshot required |
| A/12 → snapshot B/0 → late A/13 | Install coherent B snapshot as epoch switch; discard A callback |

The table specifies desired adapter behavior, **not** observed production behavior. Include generation fencing for RAF, resize observers, subscription callbacks, asset loads and context-restored handlers. Cleanup order: mark disposed/increment generation; unsubscribe; cancel RAF and timers; remove listeners/observers; release caches/GPU assets; clear focus/semantic subscriptions. Preserve authority separation under every error path.

## Risks and acceptance gaps

1. **High:** contract permits a gap the fixture refuses; independent adapters may diverge silently.
2. **High:** no explicit epoch/session identifier permits old events after restart/replay to be misclassified as fresh.
3. **High:** no typed lifecycle cleanup contract or executable tests for callback races, context loss, double-unmount, hidden-tab delivery or resize.
4. **Medium:** rules revision may jump without proof that affected overlays were fully replaced.
5. **Medium:** tick overflow and duplicate/out-of-order policy lacks canonical error taxonomy.
6. **Medium:** snapshot request debounce/backpressure and reconnect subscription ownership are undefined.

## Narrow follow-ups

- Tick protocol choice + state-machine edge oracle: add isolated tests for contiguous/coalesced decision, u64 overflow and epochs, without editing game authority.
- Async lifecycle race harness: deterministic fake RAF/subscriptions/context/resize, prove generation fencing and idempotent teardown.
- Integration seam audit: independently compare sprite/UI adapter declarations with the proposed projection lifecycle, report a minimal non-authoritative interface and test evidence.

Original source, Git branches, devices, browser, GPU, npm and release/deploy were not modified. This review owns only this report.
