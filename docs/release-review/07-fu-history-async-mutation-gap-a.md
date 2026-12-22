# DG07 async mutation gap — independent host-only audit

Task: `DIALECTIC-GRID-DG07-HISTORY-ASYNC-RACE-4C97C1-A-MUTATION-GAP-20261121-2EC4C9`

## Identity and evidence

- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (isolated detached worktree).
- SHA256 candidate `web/app.mjs`: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`.
- SHA256 candidate `web/core.mjs`: `aed52097088807db32a573003df0bc26e057a8caef068c64059b5efbe567d313`.
- SHA256 candidate `web/analysis.mjs`: `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`.
- Parent report `docs/release-review/07-fu-history-async-race-4c97c1-a.md` and matching test were **not available** in isolated candidate (neither source nor parent artifact transplanted). No claim of parent results.
- `git diff 25b4265... 7f07e440... -- web/app.mjs web/core.mjs` returned empty: all cited handler and core lines are **byte-identical in the pinned baseline and candidate**. Both thus share the identified gap.
- No production/source edits, browser, GPU, npm, devices, network, pushes or deployment.

## Source line anchors

- `web/app.mjs:28,434-437` report mutable slot and invalidation.
- `web/app.mjs:439-456` analysis snapshot at launch, asynchronous completion assigns report without generation check.
- `web/app.mjs:459-468` both export handlers gate only on report truthiness, not workspace identity.
- `web/app.mjs:628-656` `saveCell` awaits workspace editing and only afterwards invalidates (branch `changed`).
- `web/app.mjs:686-708` `resizeGrid` similarly awaits provenance before invalidate.
- `web/app.mjs:711-729` import awaits file.text and verified import, then replaces workspace and invalidates.
- `web/core.mjs:220-233` edit audit append is awaited; state changes at 231-232 before promise fulfillment.
- `web/core.mjs:236-254` resize audit append awaited; state changes at 252-253 before promise fulfillment.
- `web/core.mjs:197-205` import audit verification is awaited before constructing returned workspace.

## Executable evidence

`node tests/07-fu-history-async-mutation-gap-a.mjs` — **10/10 PASS** in Node v26.13.1.

| Case | Deterministic observation | Interpretation |
|---|---|---|
| edit / resize / import pending (3) | Old report export succeeds | Direct handler-source exercise under pending awaited operation |
| edit / resize / import successful return (3) | analysisReport null, export blocked | Correct post-await invalidation |
| edit rejection | Old report preserved | Correct for unsuccessful grid mutation; not proof of all partial-error paths |
| resize no-op | Old report preserved | Appropriate if dimensions unchanged |
| edit queued microtask | New mock grid revision paired with old exported report | **Injected seam**, demonstrates missing identity check if scheduling permits |
| import file.text pending | Old report export succeeds | Old workspace still current; launch-time policy may or may not want disablement |

**Observed vs inferred:** Tests dynamically compile the **exact candidate handler function bodies**, injecting mock DOM, workspace and clock boundaries. The pending and post-completion exports are direct observations in this harness. The edit microtask case manually linearizes the mock revision before export; it proves the guard is absent but **does not prove** that the actual `GridWorkspace` implementation yields that exact scheduling. A normal DOM click event cannot interleave within a single JavaScript microtask; queued microtasks and future async completions can. There is also an independent in-flight `runAnalysis` race at lines 444-445, not fixed by invalidation alone.

## Timing model

1. **Launch:** caller enters save/resize/import, may begin provenance await. Current report remains visible/exportable. This is often consistent if the old grid still exists.
2. **Linearization:** core commits state after awaited hash at `core.mjs:231-232` or `252-253`; import swaps `workspace` at `app.mjs:719`.
3. **Invalidation:** caller resumes and calls `invalidateAnalysis` at `app.mjs:651/704/723`. The source does not bind report to a revision/token.
4. **Late analysis:** `runAnalysis` completion can republish a pre-mutation snapshot at `app.mjs:444-445` after invalidation.

## Recommended follow-ups

1. Verify actual core `AuditTrail.append` promise settlement and microtask order with a real `GridWorkspace`, instrumented host-only at call boundaries. Do not assume the injected seam is browser-reachable.
2. Verify import `file.text` delays and nested audit verification to distinguish pre-swap from post-swap exposure.
3. Verify export click vs queued promise continuations with a VM DOM simulation, including both JSON and Markdown and late successful/rejected `runAnalysis`.
4. A future implementation should bind reports to immutable document identity plus revision and a monotonic analysis-run token; stale results must fail at both publication and export gates. Before a true edit commit, whether to hide the prior valid report is a product policy choice, not automatically a correctness bug.
