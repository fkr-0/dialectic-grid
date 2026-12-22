# DG07 history async race — 4C97C1-A (host only)

- OCP: `DIALECTIC-GRID-ASYNC-RACE-20261121-FC391E`
- Parent: `DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-INVALIDATE-PROMPT-20261121-4C97C1`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Scope: read-only application sources, Node-only deterministic source-extracted test; no browser/GPU/npm/device/network/push/CI.
- SHA256 of `web/app.mjs` at **both** refs: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`. The candidate changes `web/analysis.mjs` provider parsing/error fallback, but not the race-bearing app file.

## Result

**Confirmed, both pins vulnerable to stale report resurrection.** `runAnalysis` snapshots workspace at launch and directly publishes any later resolved `analyzeGrid` value, without checking workspace identity/revision or request generation. Explicit `invalidateAnalysis` clears the report but does not cancel/retire the pending run. A changed grid can therefore display/export an earlier hybrid result, and both export buttons become enabled again. A delayed rejection does not resurrect a report, but can overwrite the successful mutation's status with stale failure text. Concurrent runs can finish out of order: an old response overwrites a newer one, and an old `finally` prematurely enables Run.

## Exact immutable source citations (same line numbers in both pins)

- `web/app.mjs:26-28`: mutable workspace and analysisReport without version token.
- `web/app.mjs:359-373`: `renderAnalysis` sets JSON and Markdown button disabled flags from `!analysisReport`, then shows `analysisReport.summary`.
- `web/app.mjs:434-456`: invalidation nulls/report-renders; `runAnalysis` assigns after await; catch writes failure status; finally unconditionally enables Run. No revision/identity comparison.
- `web/app.mjs:459-468`: both exports consume the currently retained report without freshness check.
- `web/app.mjs:628-653`: saveCell invalidates on accepted changes (including multiplayer).
- `web/app.mjs:686-705`: resize invalidates on successful changes.
- `web/app.mjs:711-724`: successful import swaps workspace and invalidates.
- `web/app.mjs:599-622`: create also invalidates.
- `web/app.mjs:184`: additional invalidation during collaborative update.

## Deterministic observations

`node --test tests/07-fu-history-async-race-4c97c1-a.mjs`: **16/16 PASS** on 2026-11-21. Each pin executes unchanged source-extracted `renderAnalysis`, `invalidateAnalysis`, `runAnalysis` and both export functions inside a VM with controllable deferred Promise and minimal DOM sink. Six scenarios per ref cover each of saveCell, resizeGrid and importGrid with delayed success and rejection; two more per ref cover out-of-order dual completions and premature button reenable. The passed tests assert **occurrence of the defect**, not correctness of UI behavior.

- After invalidation: both export flags disabled; after old success: summary returns `STALE-HYBRID`, both flags false (enabled), JSON/Markdown handlers export old report.
- After delayed rejection: export remains disabled, but mutation success status is replaced by `Analysis failed: late failure`.
- On two runs: newest result is replaced by oldest late result; an old finalizer reenables Run while fresh request remains pending.

## Observed versus inferred

**Observed:** exact source extraction and 16 tests prove the four function interactions and export controls under deterministic injected provider timing. Git confirms identical `web/app.mjs` blob content at both pinned revisions.

**Inferred, not browser-tested:** actual user event scheduling of async `editCell`, `resize` and `importDocument` will reach the cited post-change invalidation when successful; the test models that post-mutation boundary directly rather than driving full DOM/event setup. Actual network provider latency, visual rendering and download side effects were deliberately not accessed.

## Suggested repair contract (not implemented)

1. Increment a monotonic `analysisEpoch` synchronously at every invalidation and when beginning a newer run; capture `const ticket = analysisEpoch` with snapshot identity/revision.
2. After awaited result and in catch/finally, act only if ticket is current and workspace identity/revision matches the captured snapshot. A stale completion may settle silently but must never set report, status, or buttons.
3. `exportAnalysisJson/Markdown` should reject a report whose bound workspace token differs, rather than relying solely on disabled DOM attributes.
4. Cover create and collaborative operation paths and overlap with delayed remote-provider fallback; test request cancellation separately because abort alone is not a commit guard.

## Follow-up seams

- A: synchronous mutation-before-invalidation gap, especially when `editCell` awaits provenance.
- B: stale provider timeout / local-fallback resolve and status while a newer request is active.
- C: export click/download freshness and any programmatic handler invocation at the invalidation seam.

No application source changed. Follow-up prompts have distinct ownership and the recursive delegation contract.