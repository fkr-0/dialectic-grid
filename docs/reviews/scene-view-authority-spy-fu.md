# Scene-view authority spy: follow-up rejection audit

OCP `DIALECTIC-GRID-SCENE-VIEW-AUTHORITY-SPY-20261120-20261120-79DCA7` · identity `DG-SV-AUTH-FU-AUTHORITY-SPY-20261120-C`.
Baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`; compare `agent/dg-scene-view-oracle-20261120`.
HOST-only static audit. **Verdict: NOT CERTIFIED for a real adapter.** No production scene-view implementation is in candidate; no throwing-spy, callback or teardown tests have been executed.

## Source-grounded authority boundary

| Surface | Exact repository path:lines | Finding |
|---|---|---|
| Candidate projection | `tests/scene_view_contract.rs:38-58` (candidate branch) | Private test-only `Scene` and `canonical_bytes`: tiles, overlays, player, viewport, world/rules/tick; not wire serializer or gameplay. |
| Candidate parser | Candidate `tests/scene_view_contract.rs:87-212` | Parses snapshots into fresh value, no projection installation; malformed input may return Err. |
| Candidate delta | Candidate `tests/scene_view_contract.rs:214-260` | Triple base equality, checked tick +1, staged clone, late commit `*current=staged` at 258; **only Scene data**. |
| Candidate test coverage | Candidate `tests/scene_view_contract.rs:269-344` | Four fixture tests; 315-331 rejects stale/missing and three malformed deltas with Scene equality; no authority counters or callback injection. |
| Gameplay | Baseline `src/game.rs:369-427` | `Game::execute` dispatches move, mode, builders, cell edits; observer guard at 370-376 is owned by gameplay. |
| World edit | Baseline `src/world.rs:890-960` | `apply_edit[_authorized]` checks policy then writes cells at 940-944 and increments revision. |
| World replica | Baseline `src/world.rs:962-997` | `World::apply_delta` mutates cells/revision; unrelated to identically named fixture delta. |
| Exploration | Baseline `src/exploration.rs:300-307,353-407,440-528` | Tick/claims/resources/hazards/districts/discovery are mutable even without world revision increase. |
| Governance | Baseline `src/governance.rs:520-551` | Finalization and `apply_event` change governance revisions/rules. |
| Federation | Baseline `src/federation.rs:794-866,1022-1060` | Replica application routes world/governance mutations; receiver updates inbox and counters. |
| Proposed interface | Candidate `docs/architecture/scene-view-v1-contract.md:3,7-9,13-36,40-44` | Read-only consumer contract, no exported adapter; line 34 permits strictly greater tick while fixture 224-225 requires exact successor. |
| Parent review | `docs/reviews/scene-view-teardown-authority-check.md:24-35,54-72` | Proposed schedules explicitly not executed. |

**Compile-time non-reachability only:** The candidate test `apply_delta(&mut Scene, &str)` reaches parsing, clone, cell writes, counter assignments and Scene commit. It has no `Game`, `World`, `ExplorationState`, `GovernanceState`, `ReplicaReceiver` or adapter handle. Thus it cannot invoke their mutation methods as written. This is **not** proof that future adapters are authority-free.

## Deterministic throwing-spy protocol (proposed; not executed)

Provide injectable `AuthoritySpy` trapping game command and move/collision, world edit/delta, exploration advance/claim/resource/hazard, governance propose/vote/finalize/apply and federation publish/receive. On each forbidden invocation increment a distinct counter and throw `AUTHORITY_CALLED:<method>`. Expose **read-only snapshot requests separately** and permit those. Verify trap wiring by calling each method deliberately once in a separate negative-control test: expect panic and count exactly 1.

State captured before any event:
- `P0`: owned, immutable *full projection byte copy* (2880 tiles, overlays, viewport, player, tick/world/rules). Compare exact byte arrays, not merely hashes.
- `A0`: independent source authority state digest (world and governance revision, exploration tick/rewards/claims, player/game state, federation cursors). Projection-reported revisions do not count as authority measurements.
- `C0`: per-method forbidden-call counters (zero), resync/snapshot-read/draw counters, generation/subscription/producer-epoch identities.

Fake event loop supports synchronous, queued, reentrant and throwing callbacks, with deterministic order and full event trace. For each rejected update assert `P==P0 && A==A0 && forbiddenCalls==0` and no tick/world/rules partial commit. Following first continuity loss, exactly one resync request; duplicates cannot proliferate requests. A snapshot read is a permitted control with read count 1 and forbidden count 0.

| Order | Input / fault | Required outcome |
|---|---|---|
| 0 | mount g1, subscribe s1, epoch A; install coherent snapshot (tick12, world2, rules1) | freeze P0/A0; forbiddenCalls=0 |
| 1 | base tick 11; base world/rules mismatch; duplicate; 12→14 and 12→15 gap; MAX→0 and MAX→MAX | reject all, P0/A0 identical, one coalesced resync |
| 2 | unsorted/duplicate/out-of-world edits, late invalid second edit, wrong before, no-op, unknown material; world jump/rewind; changes with no world increment or increment with empty changes; rules rewind | reject whole staged transaction, P0/A0 identical |
| 3 | malformed snapshot: bad schema/dimensions/viewport, unknown material, duplicated cell/overlay ID, omitted field, excessive size, invalid overlay | reject and **retain installed P0**; current candidate only parses standalone value, so this is future adapter coverage |
| 4 | inject throw during parsing, staging, before install, resync request, draw callback; both callback→dispose and dispose→callback | no forbidden call, no partial scene; precommit throw retains P0. After successful commit, draw failure may retain coherent P1, not an assumed rollback |
| 5 | unmount g1 during queued resync; force stale completion/delta/duplicate callback and synchronous dispose reentry | no install/draw/request/resubscription/resource resurrection; P0/A0 retained |
| 6 | mount g2/s2/epoch B; deliver old g1/s1/A then coherent g2/s2/B snapshot | only g2 valid callback can install; no stale projection, authority unchanged |
| 7 | positive accepted 12→13 / world2→3 with two cells 66,11:1→5 and 143,19:1→8 | P1 changed coherently, A0 unchanged, forbiddenCalls=0 |
| 8 | direct invocation of each authority spy trap (negative control) | each trap throws and increments its dedicated counter; proves instrumentation is connected |

Record `event_id, generation, subscription, epoch, P_before/P_after bytes, A_before/A_after digest, forbidden counters, resync count, exception and draw count`. Test both queue-order permutations and reentrant callbacks. Use `catch_unwind` where deliberate panics are trapped.

## Additional falsification findings

1. Candidate `tests/scene_view_contract.rs:224-229,232-259` accepts rules revision increases without complete replacement overlays; contract overlays can be rules dependent. Add a rejected test or specified replacement semantics.
2. Snapshot overlay parser `tests/scene_view_contract.rs:182-192` requires six tokens but does not consume the sixth and accepts arbitrary unrecognized directive lines; strict grammar incomplete.
3. Viewport arithmetic `tests/scene_view_contract.rs:145-146` uses `x+w` and `y+h` with `i32`; pathological positive values may debug-panic instead of returning `Err`. Check with a minimal overflow fixture.
4. Comparing only authoritative revisions would miss player movement/exploration claims; require digest and traps.
5. There is no callback/unmount lifecycle in candidate `tests/scene_view_contract.rs:1-344`, hence successful fixture tests cannot certify teardown.
6. The candidate's positive `accepted_edit_changes_only_projection_not_game_authority` name at lines 333-344 does **not** include a game authority spy, only Scene field assertions.

## Reproducibility and outcome

Inspected via host-side read-only `git show`, `git diff --stat`, `rg`, numbered baseline source. No cargo test executed in immutable original checkout; no browser/GPU/npm/network Git/deploy or hardware touched. All runtime spy claims above remain **test designs**, not passed tests.

Three uniquely scoped follow-ups for canonical OCP:
- `DG-SV-AUTH-SPY-TRAP-COVERAGE-20261120-A`: enumerate and separately calibrate every gameplay/world/exploration/governance/federation mutation trap; independently demonstrate one intentional panic per hook. Own a distinct review artifact.
- `DG-SV-AUTH-SPY-SNAPSHOT-FAULT-20261120-B`: malformed snapshot parser and install atomicity, overflow/unknown-line and overlay tests, complete P/A byte controls. Own a distinct review artifact.
- `DG-SV-AUTH-SPY-TEARDOWN-EPOCH-20261120-C`: deterministic callback exception and g1→g2 resync/teardown permutation harness, coalescing and no-authority controls. Own a distinct review artifact.

All child tasks must preserve the same HOST-only/no browser/GPU/npm/network Git/deploy/no hardware and original-repository read-only restrictions; must report exact paths/lines, negative controls and checkpoint. Sending prompts is not evidence of their completion.
