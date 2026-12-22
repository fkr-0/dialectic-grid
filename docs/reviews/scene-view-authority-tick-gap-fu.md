# Scene-view tick/gap independent fixture audit

Identity: `DG-SV-AUTH-FU-TICK-GAP-20261120-A`  
OCP: `DIALECTIC-GRID-SCENE-VIEW-AUTHORITY-TICK-GAP-20261120-20261120-F47A37`  
Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`; candidate: `agent/dg-scene-view-oracle-20261120`.

## Verified repository evidence

- Candidate `tests/scene_view_contract.rs:214-231`: exact installed base triple equality, `bt.checked_add(1)` tick, world +0/+1 and non-rewinding rules. At MAX, checked addition errors. The error expression short-circuits before staging.
- Candidate `tests/scene_view_contract.rs:232-259`: copy-on-write staging, sorted/unique index, before-material check, change/world-revision parity, final atomic assignment. `tests/scene_view_contract.rs:315-330` compares rejected scenes against full prior scene; `:333-344` covers accepted projected edit but not a throwing authority spy.
- Candidate `fixtures/scene-view-v1/edit.scene:1-7`: `(12,2,1)` -> `(13,3,1)`, two cell edits, accept. `missing-delta.scene:1-6`: `(12,2,1)` -> `(15,3,1)`, one edit, reject. `stale-delta.scene:1-6`: base `(11,2,1)` -> `(13,3,1)`, reject. **No checked-in 12->14 fixture**; the parent review `docs/reviews/scene-view-teardown-authority-check.md` R11.2 is an *additional proposed* trace using empty changes and unchanged world revision.
- Candidate `docs/architecture/scene-view-v1-contract.md:28,34-36`: prose permits any strictly increasing render tick yet demands resync on gaps. Candidate implementation chooses the stronger contiguous +1 predicate. The candidate is a test-local fixture oracle, not a production subscriber, scheduler or adapter.

## Deterministic single-delta matrix

Initial state is the accepted snapshot A `(tick=12, world=2, rules=1)`, except MAX rows, which begin at `tick=18446744073709551615`. All rows can be evaluated independently by invoking candidate test-local `apply_delta`; rejection must leave the **entire** Scene equal to its cloned prior value. `C` means one valid change `(66,11,1,5)`, `∅` means none. Fixture text retains `kind delta`, `schema scene-view-v1` and `expect` as shown in the source fixtures.

| ID | Base triple | New `(tick,world,rules)` | Cells | Candidate oracle | Rejection reason / control |
|---|---|---|---|---|---|
| T1 | 12,2,1 | 13,3,1 | C | accept | positive contiguous edit; source edit fixture additionally changes `(143,19)` |
| T2 | 12,2,1 | 13,2,1 | ∅ | accept | positive presentation-only tick, source predicate permits it |
| T3 | 12,2,1 | 14,2,1 | ∅ | reject | gap despite `tick>base`; R11.2 negative |
| T4 | 12,2,1 | 15,3,1 | C | reject | exact missing-delta fixture |
| T5 | 12,2,1 | 12,2,1 | ∅ | reject | duplicate tick, not a new delta |
| T6 | 11,2,1 | 13,3,1 | C | reject | exact stale-delta fixture (base mismatch) |
| T7 | 12,2,1 | 11,2,1 | ∅ | reject | backward tick |
| T8 | MAX,2,1 | 0,2,1 | ∅ | reject | checked-add overflow; no modulo wrap |
| T9 | MAX,2,1 | MAX,2,1 | ∅ | reject | checked-add overflow, not idempotent apply |
| T10 | 12,2,1 | 13,3,1 | ∅ | reject | world revision rises without changed cell |
| T11 | 12,2,1 | 13,2,1 | C | reject | change without world revision rise |
| T12 | 12,3,1 | 13,3,1 | ∅ | reject | stale world-base negative control |
| T13 | 12,2,2 | 13,2,2 | ∅ | reject | stale rules-base negative control |

For T1 and T4, the one-cell input is otherwise valid against the initial snapshot; no unrelated validation error may explain the tick verdict. For T8/T9, construct a valid cloned Scene with tick=MAX before the call; there is no checked-in MAX fixture. These are code-predicate deductions from `:224-230`, not claims of executed Rust tests. Same-tick duplicate has no special idempotent-drop path inside `apply_delta`; the parent review permits such a policy in a future adapter.

## Reproducible event order and boundary of proof

Proposed harness order: mount g1/s1/epoch A; install A/12; deliver T3; synchronously reenter with T1 before request returns; deliver T3 again then T5 in both orders; install coherent A/20; deliver stale A/13; switch with explicitly authenticated B/0 snapshot; force-deliver late A/21. Separate g2/s2/A MAX trace: deliver T8 then T9 (reverse order in second run); unmount before queued completion; remount g3/s3/B/0; force stale s2 callback. Assert after each event: frozen projection bytes, `(tick,world,rules)`, request count, `resync_pending`, generation/subscription/epoch, zero authority calls and unchanged authoritative-state bytes. Reentrant request must mark pending before callback. This schedule is the exact R11/R12 target of `docs/reviews/scene-view-teardown-authority-check.md`, not something the candidate fixture executes.

Expected harness outcomes: T3 first changes phase to AwaitSnapshot with **one** request; all later deltas until coherent snapshot leave P12 unchanged and request count 1; successful A/20 clears pending; old A/13 cannot mutate P20; B/0 requires new epoch lineage. T8/T9 likewise leave Pmax untouched with at most one request; all canceled g2 callbacks after unmount have zero effects on g3. Negative controls: accept T1/T2 in fresh Live state, but reject T1 after T3; do not count a wrong-generation callback as another resync; do not treat A/0 as a permitted wrap in the same epoch. Tie order reversal and force-delivery after cancellation are mandatory.

## Independent oracle assertions and limitations

The statically inspectable predicate is `base == current.triple && checked_add(base.tick,1) == new.tick` coupled with revision/cell invariants; the 13 matrix rows above follow by direct Boolean evaluation. **No dynamic harness was run**, and no production callback/request/epoch/authority-spy implementation exists in this candidate fixture. In particular, the parent review's `requests=1`, no authority calls and teardown-fencing assertions cannot be certified from these fixture tests. Source test `canonical_bytes` is test-local; no published wire serialization claim follows.

Narrow follow-ups: (1) executable MAX and duplicate fixture coverage in test-only oracle, (2) deterministic reentrant resync/epoch scheduler with canceled callback delivery, (3) contract reconciliation of strictly-greater tick prose versus contiguous +1 predicate, including rules-overlay completeness. Each requires independent ownership and explicit host-only constraints.

## Three dispatch-ready distinct follow-up briefs (not dispatched)

Operator health at inspection: `chatgpt-ops status` reported `admission.allowed=false`, `concurrent_window_cap=0`, memory 90.61% versus 66% policy limit. This is a hard resource-health gate. No prompt file was written outside this review's exclusive ownership, and no OCP child task was claimed or sent. The following uniquely identified briefs require materializing as three prompt files **only after** capacity and ownership allow it. Every child prompt must append the user's complete **MANDATORY RECURSIVE DELEGATION CONTRACT** and **SPECIAL CAMPAIGN RULE** verbatim; these briefs alone are not complete recursive prompts.

### DG-SV-AUTH-TICK-FIXTURE-MAX-FU-20261120-B

Repository `dialectic-grid`; HOST-only. Independently implement or review a *test-only* bounded fixture extension for candidate `tests/scene_view_contract.rs`, not production code. Ownership: only a new isolated fixture test/review artifact assigned by the operator, no overlap with `docs/reviews/scene-view-authority-tick-gap-fu.md`. Demonstrate executable T2/T3/T5/T8/T9/T10/T11/T12/T13 from the matrix, compare full cloned scene before/after, positive T1 control, and `u64::MAX` checked-add no panic. Include exact `cargo test` command/results or explain why no execution. No browser/GPU/npm/network Git/deployment. Deliver commit or review artifact, line spans, and negative controls; create follow-ups for unresolved failures.

### DG-SV-AUTH-REENTRANT-EPOCH-FU-20261120-C

Repository `dialectic-grid`; HOST-only. Own a *separate* deterministic in-memory scheduler/oracle review artifact, not candidate source changes. Reproduce parent review R11.1–R12.4 in both tied-event orders with synchronous request callback reentry, pending-before-callback assertion, force delivery of canceled callbacks, epoch and generation fences, full immutable projection snapshots and throwing authority spy. Cap at 1000 events, no real-time sleeps. Distinguish expected spec assertions from actual implemented code and list exact failures. No browser/GPU/npm/network Git/deployment. Deliver reproducible event log, assertions, negative controls and narrowly bounded followups.

### DG-SV-AUTH-CONTRACT-RECONCILE-FU-20261120-D

Repository `dialectic-grid`; HOST-only, read-only independent specification audit. Own a separate review artifact only. Compare candidate `docs/architecture/scene-view-v1-contract.md:28,34-36` against `tests/scene_view_contract.rs:214-259` and existing R11/R12 review. Specify whether v1 enforces contiguous +1 or supports cumulative deltas, and falsify both choices using 12→13/14/15, duplicate, MAX→0/MAX, stale base, rules-revision-only overlay incompleteness. Propose exact specification wording, epoch identity and duplicate policy without editing source; include evidence line spans, test cases, limitations, followups. No browser/GPU/npm/network Git/deployment.
