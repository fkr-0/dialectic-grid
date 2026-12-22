# Scene View — tick protocol follow-up (independent falsification)

OCP: `DIALECTIC-GRID-DG-SV-FU-TICK-PROTOCOL-20261120-792945-A-20261120-F4A93B`  
Parent: `DIALECTIC-GRID-20261120-SCENE-VIEW-LIFECYCLE-TICKS-E63A20-20261120-792945`  
Candidate branch: `agent/dg-scene-view-oracle-20261120`. Host-only static review; **no production serializer or adapter is demonstrated**.

## Finding: the contract is not self-consistent

The proposed contract accepts any `render_tick > base_render_tick` with an exact installed base (candidate `docs/architecture/scene-view-v1-contract.md:34`), yet requires full resync for missing ticks (:36). Its candidate oracle specifically requires `tick == base.checked_add(1)` (`tests/scene_view_contract.rs:214-230`); this rejects every skipped tick. Both cannot be normative. The parent review already identifies this discrepancy (`docs/reviews/scene-view-lifecycle-ticks.md`, “Critical contradiction”).

**Decision recommended for v1: contiguous transport ticks.** One delta advances exactly one tick, even if no tile changes. Visual frames may be dropped independently. Coalesced transport deltas are **not supported** merely because they carry cumulative tile changes: there is no declared range, completeness proof or rule for intermediate revision events. A future coalesced v2 requires explicit `from_tick`, `through_tick`, guaranteed cumulative before/after preconditions and complete replacement semantics for every derived projection. This is a proposed clarification, not an implementation claim.

## Safe normative grammar (proposed)

Use producer epoch `E` and subscriber generation `G`, both distinct from `render_tick`; these are **new required protocol concepts absent from the current fixture schema**. A v1 instance is:

```text
Snapshot(E, G, tick:u64, world:u64, rules:u64, coherent_full_projection)
Delta(E, G, base_tick:u64, tick:u64,
      base_world:u64, world:u64, base_rules:u64, rules:u64,
      sorted_changes, complete_rules_projection_if_changed)
```

1. A snapshot is installed only from the currently subscribed `(E,G)`, atomically and as a coherent full projection; explicitly switching epoch requires a new full snapshot. It may begin at tick zero. A lower tick within the *same* epoch must not be treated as an ordinary delta or silent rewind.
2. A delta is eligible only when live at exactly the same epoch and generation, all three base values match installed values, and `base_tick.checked_add(1) == tick`. Overflow, duplicate, stale, reordered, and gap deltas do not mutate installed state.
3. `world >= base_world` and `world == base_world` iff no changed cells; if any cells changed, `world == base_world.checked_add(1)`. Every sorted unique coordinate is globally valid, material IDs are valid, and each old material matches the installed tile. Check world overflow, rather than saturating silently. This restates candidate :34 and oracle `tests/scene_view_contract.rs:224-253`.
4. `rules >= base_rules` is insufficient for presentation correctness. If `rules > base_rules` (including jumps by 2+), accept only a protocol-explicit **complete replacement** of every rules-dependent overlay/status and proof that it corresponds to the new revision; otherwise reject and resync. No rule revision conveys gameplay authorization (contract :26-28, :34-36). If neither replacement structure nor proof is defined, conservative v1 behavior is **resync on every rules increase**.
5. `u64::MAX` is terminal for a tick counter. A delta from base MAX to 0 or MAX is invalid; require new `E` and full snapshot, fence old callbacks. At `world == MAX`, a further world edit similarly requires reset/new coherent snapshot under a specified revision epoch. Rules revision overflow requires a new epoch; neither counter wraps.
6. On invalid delta: no partial tile/player/overlay/revision/tick installation. Gap or uncertain continuity schedules one debounced snapshot request for current generation and leaves `AwaitSnapshot`; duplicates and old-epoch callbacks may be safely ignored without redundant requests once independently identified. Never apply a late delta while waiting.
7. Every asynchronous handler checks epoch/generation and liveness *before* mutation or drawing. Presentation state is not world, collision, gameplay, governance or federation authority (contract :7, :42-44).

### Deterministic table-driven outcomes

Notation: `A/12/2/1` = epoch/tick/world/rules, installed; `Δ(base→current;world;rules;cells;overlay)`. Each rejected candidate leaves the original scene byte-identical. `S` = fresh coherent snapshot, `R` = one resync, `I` = ignore.

| Starting state | Input | Expected | Reason |
|---|---|---|---|
| live A/12/2/1 | Δ(12→13;2;1;0;none) | accept A/13/2/1 | contiguous no-op |
| live A/12/2/1 | Δ(12→14;2;1;0;none) | reject + R | skipped tick 13; literal contract :34 would admit, oracle :225 rejects |
| live A/12/2/1 | Δ(12→13;3;1;1 valid;none) | accept A/13/3/1 | exactly one world edit, precondition verified |
| live A/12/2/1 | Δ(12→13;3;1;0;none) | reject + R | revision/change mismatch (:252-253) |
| live A/12/2/1 | Δ(11→13;2;1;0;none) | reject + R | stale base triple (:224) |
| live A/12/2/1 | Δ(12→12;2;1;0;none) | reject/I | non-increase or duplicate |
| live A/12/2/1 | Δ(12→13;2;2;0;none) | reject + R | missing complete rules projection |
| live A/12/2/1 | Δ(12→13;2;3;0;complete verified) | **conditional accept** | jump permitted only with explicit complete replacement; candidate oracle currently accepts without verification |
| live A/12/2/1 | Δ(12→13;2;0;0;none) | reject + R | rules regression (:228) |
| live A/MAX/2/1 | Δ(MAX→0;2;1;0;none) | reject + R | `checked_add` fails (:225) |
| live A/MAX/2/1 | Δ(MAX→MAX;2;1;0;none) | reject + R | no successor in same epoch |
| live A/MAX/2/1 | S(B/0/2/1) then late Δ(A/MAX→0) | install B/0; I late A | explicit epoch switch, old generation fenced |
| live A/12/2/1 | Δ(B:12→13;2;1;0;none) | I + optional R | wrong epoch; no mutation |
| awaiting snapshot A | Δ(A:12→13;2;1;0;none) | I | only coherent snapshot can leave resync state |
| live A/12/MAX/1 | Δ(12→13;MAX;1;1 valid;none) | reject + R | world revision overflow; no saturation |
| live A/12/2/MAX | Δ(12→13;2;0;0;none) | reject + R | rules revision must not wrap |

The line references describe the candidate only, not current game behavior. The fixture oracle has no epoch or generation input and no rules-dependent overlay completeness validation; therefore it cannot establish the conditional acceptance rows. Its `world > bw.saturating_add(1)` check (`tests/scene_view_contract.rs:226-227`) also risks treating `MAX` as a valid ceiling rather than explicitly declaring overflow: actual edit detection still needs a separate checked successor.

## Verification

Exact command (executed against the designated isolated worktree):

```text
cargo test --manifest-path /home/user/.ws-bridge/worktrees/dialectic-grid-28552954/Cargo.toml --test scene_view_contract
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.16s
     Running tests/scene_view_contract.rs (/home/user/.ws-bridge/worktrees/dialectic-grid-28552954/target/debug/deps/scene_view_contract-6db20f5142b83162)
running 4 tests
test accepted_edit_changes_only_projection_not_game_authority ... ok
test world_extent_and_district_seams_are_not_truncated_to_a_viewport ... ok
test atomic_failures_leave_all_scene_and_graphics_free_fields_unchanged ... ok
test all_canonical_fixtures_are_deterministic_and_expectations_hold ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Exit code 0. These are existing tests, **not** executions of the table above; only the four existing oracle tests were run. No browser/GPU/npm/network Git/deploy was invoked.

## Narrow independent follow-up specifications

These are newly scoped work requests, distinct from the already queued teardown-races and adapter-seam follow-ups. They must use unique OCP IDs and preserve the recursive delegation and HOST-only rules in the parent prompt.

1. **Contiguous-vs-coalesced counterexample harness** — isolated table-driven Rust *test-only* oracle in separate worktree; cases base=12→13/14, coalesced disjoint updates, duplicate, reordered, atomicity; compare candidate contract :34-36 against oracle :224-259 and report normative choice. No production or authority edits. Deliver test diff, actual cargo output, file:line claims.
2. **Counter exhaustion and epoch fencing** — isolated test-only state machine for MAX−1, MAX, wrap attempts, epoch A→B tick reset, replay rewind, late old-epoch callback. Declare exact state before/after, request count and invariants. Deliver deterministic table, test output, review note; no devices/browser/GPU.
3. **Rules revision completeness and world overflow** — independently falsify rules 1→2 and 1→3 with/without full overlay replacement; world MAX same-revision/no-op vs edit, strict checked increment, transactional no-partial-update. Deliver counterexamples, tests, review with schema deficiency explicitly flagged; no production changes.

Only this review file is owned in this task. Do not confuse these specifications with evidence that three workers were dispatched; dispatch requires separate canonical operator receipts.
