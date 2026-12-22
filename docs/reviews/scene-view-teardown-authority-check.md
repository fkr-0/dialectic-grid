# Scene View — projection continuity and authority falsification

OCP: `DIALECTIC-GRID-20261120-SCENE-TEARDOWN-PROJECTION-AUTHORITY-20261120-9B3172`  
Parent: `DIALECTIC-GRID-DG-SV-FU-TEARDOWN-RACES-20261120-792945-B-20261120-D4D123`  
Identity: `DG-SV-FU-TEARDOWN-AUTHORITY-20261120-C`

Scope: host-only read-only candidate/source inspection. This review is a **design-level deterministic trace specification**, not an executed asynchronous harness. No browser/GPU/npm/network Git/deployment, source edits or production adapter assertions.

## Evidence versus claim

| Exact candidate evidence | Consequence |
|---|---|
| `docs/architecture/scene-view-v1-contract.md` lines 3, 7–9 | Scene view is a proposed projection; world/game/exploration own authority; no production export. |
| Contract lines 28 and 34–36 | Tick is producer-local presentation sequence; `render_tick > base_render_tick` conflicts with mandatory gap resync. |
| Candidate `tests/scene_view_contract.rs` lines 214–231 | Exact `(base_tick,base_world,base_rules)` equality, `checked_add(1)` and revision constraints. This fixture picks contiguous ticks. |
| Candidate test lines 232–259 | Staging clone and atomic assignment after validations; rejected changes leave the entire scene untouched. |
| Candidate tests lines 269–344 | Four fixture tests verify deterministic data, rejection atomicity and projected edits; not teardown, epochs or authority spies. |
| `fixtures/scene-view-v1/missing-delta.scene` lines 1–6 | `base 12 2 1; revisions 3 1 15; change 66 11 1 5; expect reject`. It is **12→15**, not the R11 12→14 trace. |
| `fixtures/scene-view-v1/stale-delta.scene` lines 1–6 | `base 11 2 1; revisions 3 1 13; ...; expect reject`. |
| `fixtures/scene-view-v1/edit.scene` lines 1–7 | `base 12 2 1; revisions 3 1 13`; two changes at (66,11) 1→5 and (143,19) 1→8; expected accept. |
| `docs/reviews/scene-view-lifecycle-ticks.md` | Explicitly recommends contiguous +1, new epoch on rewind/overflow, and generation-fenced callbacks. |
| `docs/reviews/scene-view-teardown-races-followup.md` R11–R12 | Race schedule and assertions are proposals, not executed tests. |

No candidate `src/scene_view.rs` exists. In particular, projection-only Rust data does **not** itself demonstrate absence of a future adapter's gameplay calls.

## Reference oracle (needed before acceptance)

State `(mount_generation, subscription_id, producer_epoch, phase, projection, tick, world_revision, rules_revision, resync_pending)`. All callbacks capture their generation, subscription and epoch. Projection bytes include tiles, viewport, player, overlays, all three counters; authoritative game/world/exploration revisions are separately instrumented. Define `freeze(P)` as an immutable byte copy (candidate `canonical_bytes` is a test-local format only, not a canonical wire serializer).

1. If disposed, wrong generation/subscription/epoch or not in a delta-accepting live state, drop before snapshot request or any mutation. This is a **silent late-event discard**, not a new resync.
2. Valid delta requires matching installed base triple and `new_tick == old_tick.checked_add(1)`, world revision nondecreasing and at most +1, rules revision nondecreasing, strict global sorted changes, correct before materials, exactly one world revision increase iff changes exist. Additional rules-overlay completeness is *not* proved by current fixture.
3. Gap or genuine inconsistent live delta: set AwaitSnapshot, issue at most one pending request per active generation/epoch, reject all deltas until coherent snapshot installs. Distinguish same-tick duplicates (idempotent drop permitted) from gaps; never reinterpret gap as a coalesced cumulative payload.
4. Full snapshot is an atomic coherent install, including epoch identifier; epoch change invalidates old subscription callbacks, disallows old-epoch rewind and resets pending resync. Epoch/snapshot lineage must be specified by adapter: the current candidate fixture has **no epoch field**.
5. At `u64::MAX`, `checked_add(1)` is None. Reject MAX→0 and MAX→MAX; require new epoch + full snapshot, never wrap.
6. Every event asserts `authorityCall == 0` with a throwing spy for game actions, collision, world edits, governance and federation API mutations. Snapshot requests are read-only producer calls, not authority. Check separately that game/world/exploration authoritative revision snapshots remain bit-identical, including on exception paths.

## Deterministic R11 / R12 traces and expected audit

| Trace step | Projection and request assertions |
|---|---|
| R11.1 mount g1, subscribe s1/A, accept coherent snapshot A/12/W2/R1 | Live, frozen P12; resyncPending=false; requests=0; authority=0 |
| R11.2 deliver s1/A delta base(12,2,1)→(14,2,1), empty changes | Reject gap; `freeze(P)==P12`; tick=12; requests=1; pending=true; authority=0 |
| R11.3 deliver s1/A delta base(12,2,1)→(13,2,1) before snapshot | Reject even though contiguous, since awaiting coherent replacement; bytes still P12; requests=1 |
| R11.4 repeat malformed gap and duplicate callback, arbitrary order | Same P12, requests=1; zero install and authority; no queued-request proliferation |
| R11.5 deliver coherent A/20 snapshot for current s1/g1 | Atomic P20 install, pending=false; subsequent stale A/13 rejected; no mutation of P20 |
| R11.6 switch to epoch B/0 with coherent snapshot, late A/21 | B/0 installs only with explicit new epoch lineage; A/21 rejected; no old-epoch rewind |
| R12.1 mount g2, snapshot A/MAX/W2/R1 | Live Pmax and tick=18446744073709551615 |
| R12.2 deliver base MAX→0, and separately MAX→MAX | Both rejected; Pmax bytes retained; one resync request; no panic/wrap or authority |
| R12.3 unmount g2, force-deliver queued resync completion/snapshot/old delta | Generation invalidated before teardown; no projection/install/request/draw/authority or resource resurrection |
| R12.4 remount g3, subscribe s3/B, coherent snapshot B/0; force late s2/A completion | B/0 allowed only in new lineage; late s2/A has zero effects; g3 request accounting independent |

For each row compare full audit-log suffix and immutable authoritative-state snapshots, not just the resulting `tick`. Queue same-step ties in both insertion orders and force-deliver canceled callbacks. Bounded scheduler ≤1000 events; no implicit real-time delays. A request callback that synchronously invokes another rejected delta must still observe `resync_pending=true` before it enters, guaranteeing coalescing.

## Rejection matrix (all must preserve complete prior projection and authority=0)

- base tick/world/rules mismatch; gap; stale and duplicate delivery; out-of-order; MAX overflow; wrong epoch, mount generation or subscription; delta while AwaitSnapshot.
- changed-cell unsorted/duplicate, out of bounds, bad before/after material, no-op cell, world revision jump/rewind, changes without world revision +1, world revision +1 with empty changes; rules revision rewind; rules revision increase without complete overlays (requires new contract field/check).
- invalid schema/dimensions/material/IDs, malformed snapshot, rejected epoch rewind without new identity; injected exception during projection preparation, request, callback, drawing and teardown.
- Snapshot and delta must be validated and staged before install; no partially changed tiles, overlays, viewport, player, counters or graphics handles.

## Acceptance and unresolved specification decisions

**Verified statically:** exact fixture rejects 12→15, stale base 11 and accepts 12→13; candidate clone/transaction code enforces contiguous +1 with checked overflow; no current scene-view authority API implementation is shown.

**Not verified dynamically:** R11/R12 event ordering, pending-request coalescing, epoch switch fencing, game-authority spying, exception safety and reentrant teardown. Existing four passed tests cited by lifecycle review do not cover them.

Required decisions prior to integration:
1. Amend broad contract `tick > base` to exact `checked_add(1)`, or define and test a cumulative-range transport; candidate fixture currently chooses the former.
2. Specify `epoch`, subscription identity and snapshot authenticity across reconnect/replay, including MAX rollover.
3. Decide duplicate policy (silent idempotent drop versus resync), error taxonomy, cancellation of pending request on unmount, and exact resync request lifecycle.
4. Require complete rules-dependent overlay replacement when rules revision changes; current fixture only checks nondecrease.
5. Add deterministic fake scheduler + throwing authority spy and run both orderings; until then this review is a **conditional acceptance specification**, not test certification.

No changes to source, fixtures, branches or Git state were made by this review.
