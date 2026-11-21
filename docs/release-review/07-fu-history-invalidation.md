# DG07 History Invalidation — host-only verification (2026-11-21)

- Parent OCP: `DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-INVALIDATE-PROMPT-20261121-4C97C1`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Worktree: `/home/user/.ws-bridge/worktrees/dg07-history-invalidation-4c97c1` (detached at candidate)
- Scope: report invalidation, persistence/recovery and successful/failed import. No browser/DOM execution, network or implementation modification.

## Source-proven transitions

| Action | In-memory report | Analysis sink / exports (source-inferred DOM) | Workspace/localStorage |
| --- | --- | --- | --- |
| successful hybrid `runAnalysis` | new hybrid report | rendered, JSON+Markdown exports enabled | unchanged |
| changed local `saveCell` | cleared | summary reset, cells and semantic nodes removed, exports disabled | mutation persisted if storage succeeds |
| no-op local `saveCell` | retained | unchanged | no persist call |
| accepted multiplayer `saveCell` | cleared | disabled | persistence attempted |
| successful `resizeGrid`, `createGrid` | cleared | disabled | persistence attempted |
| successful `importGrid` | cleared | disabled | imported grid persisted if possible |
| invalid/rejected `importGrid` | retained | unchanged | workspace not replaced when import rejects |
| `localStorage.setItem` fails after mutation | cleared | disabled | old storage value can remain |
| fresh bootstrap, valid stored grid | null | disabled (initialized before recovery) | grid restored, analysis not restored |
| fresh bootstrap, invalid stored grid | null | disabled | stored data left untouched; default grid created |
| new local-only analysis after mutation | local-only report | re-enabled, new local-only content | current grid unchanged |
| report previously downloaded externally | no reference preserved by app | cannot re-export cleared report from app | previously downloaded file remains external to app's memory |

### Exact source anchors (candidate; baseline relevant lifecycle identical)

- `web/app.mjs:359-370`: renderAnalysis sets both `disabled = !analysisReport`, clears cells and semantic containers, and resets empty summary.
- `web/app.mjs:434-437`: invalidateAnalysis assigns null and calls renderAnalysis.
- `web/app.mjs:439-456`: async analysis; successful completion reassigns report and renders; no revision identity guard against in-flight concurrent mutation is visible here.
- `web/app.mjs:459-469`: export guards return when report null and generate downloaded JSON/Markdown only when report exists.
- `web/app.mjs:484-499`: exportJson serializes grid to localStorage; persistence failures caught, never recreate report.
- `web/app.mjs:603-624,628-657,688-708`: new grid, accepted collaborative edit, changed local edit, successful resize invalidate. No-op edits return without invalidation.
- `web/app.mjs:711-730`: import replaces workspace before render/invalidate only after importDocument resolves; rejected import catches and retains original.
- `web/app.mjs:769-792`: renderAnalysis starts disabled; bootstrap recovers only GridWorkspace, not analysisReport; corrupt storage left untouched.

## Baseline/candidate comparison

`git diff 25b4265 7f07e44 -- web/app.mjs` gave no differences. Therefore the UI lifecycle boundaries listed above are identical across both pinned revisions; differences in analysis engine semantics or provider parsing outside this file are not ruled out. A report's `engine.mode` distinguishes hybrid and local-only when runAnalysis resolves, but has no bearing on invalidateAnalysis clearing behavior.

## Deterministic verification

`node tests/07-fu-history-invalidation.mjs` exited 0: **14/14 passing**.

1. hybrid report enables exports
2. changed save clears sink and exports
3. no-op save retains report
4. external report survives local mutation
5. local fallback restores export for new report
6. fallback does not alter an exported hybrid report
7. valid import invalidates
8. invalid import retains
9. failed persistence leaves report invalidated
10. valid recovery does not recover report
11. invalid recovery creates default without report
12. invalidation is idempotent
13. baseline and candidate guard report exports
14. baseline and candidate successful save/import paths call invalidation

**Evidence classification:** source regex checks and deterministic state-model assertions were executed on the host. Modeled state transitions are not observed application DOM events; button disablement and node removal are inferred directly from the reviewed implementation. External report retention means a previously completed download (outside the app's state), not retained report history within the app. Any browser behavior or actual download success remains untested by design.

## Known seam and further verification

An in-flight `runAnalysis` may resolve after a mutation and assign a stale report to `analysisReport` because the inspected async completion path does not compare the captured snapshot's revision or workspace identity with current state. This is **source-inferred, unproven runtime behavior** and assigned to a distinct follow-up. Other follow-ups cover recovery revision provenance and export conversion/download failure handling.

## SHA-256 (artifact digests)

- `web/app.mjs`: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`
- `tests/07-fu-history-invalidation.mjs`: `d10119779ef2f7892fcd15232bed8107bbee0431c79a28d771b82a1e9426c597`
- Followup prompt async-race: `fc391e0c81436b2f17e8137932bb9974d4d4895bccec82ba3f6997b1e3a24e81`
- Followup prompt recovery-revision: `4835ac18eefdb2673d3ca3bcb917c342c1fa5841bc705781de0363033c3d4692`
- Followup prompt export-failure: `647ce2267b183d000c85f6ae13d97a315804b189729d0152480f638568486ff6`

OCP delivery receipts are tracked separately; task admission or sending is not test completion.
