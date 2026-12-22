# DG07 history stale-sink export interleave — host-only review

- OCP: `DIALECTIC-GRID-DG07-HISTORY-STALE-SINK-EXPORT-INTERLEAVE-202611-20261121-432558`
- Parent: `DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-STALE-PROMPT-20261121-7880B2`
- Read-only implementation pins: baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`, candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.
- Source SHA256 `web/app.mjs`: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`.
- Evidence: `07-fu-history-export-interleave-evidence.mjs` (SHA256 `b96ad3709df17a37aec1747e25e6554429830df5421325838453a038f2b89f15`), `07-fu-history-export-interleave-evidence.json` (SHA256 `4f79b7a7a0a5f261487cdc81d162eeb1758cf50be207d1c8756183854db355be`).
- Run: `node docs/release-review/07-fu-history-export-interleave-evidence.mjs` — PASS, 16 deterministic cases, 48 invocation checkpoints, 40 JSON/Markdown paired exports (80 byte payloads).

## Observed source behavior

`runAnalysis()` awaits `analyzeGrid(workspace.snapshot(), ...)` and then unconditionally assigns the resolved report to module-global `analysisReport`. No run sequence token or promise-generation check exists. Both candidate and baseline have the same handlers. `exportAnalysisJson()` and `exportAnalysisMarkdown()` each return only if `!analysisReport`, then synchronously pass the *current* report to `analysisReportToJson` / `analysisReportToMarkdown`, and synchronously pass the resulting string to `download`. Export results therefore depend on **invocation-time** global reference, not the state after later promise completion.

The extracted event handlers were executed in a Node VM, with real `web/analysis.mjs` serialization functions and deterministic snapshots. The download stub captures exact returned JS strings, UTF-8 byte lengths, MIME types and SHA256 values. No browser, network, GPU, npm, or implementation mutation. The `hybrid` mock is a valid serialized report with a synthetic semantic supplement, not evidence of a real API request.

| Promise settlement order | Both pending, no prior sink | Both pending, prior sink | First resolved, second pending | Both resolved |
|---|---|---|---|---|
| Newer then older | no export | PRIOR | NEWER | OLDER (stale) |
| Older then newer | no export | PRIOR | OLDER | NEWER |

All four older/newer mode pairs (`local/local`, `local/hybrid`, `hybrid/local`, `hybrid/hybrid`) and both prior-sink choices were exercised in both directions: 2 × 2 × 2 × 2 = 16 cases. At every exported invocation, actual JSON and Markdown strings match the serializer outputs for the captured identity **byte-for-byte**. The evidence JSON contains full unabridged payload strings for all 80 exports with per-payload byte length and SHA256. There is no delayed export that changes earlier downloaded payload bytes.

When newer completes before older, final `analysisReport` is OLDER even though the newer analysis had already completed and been exported. `renderAnalysis` can re-enable export buttons when a sink is present; disabling the run button does not make `runAnalysis` or export handler calls idempotent when invoked programmatically. The extracted harness invokes two runs directly to test reentrancy; ordinary UI click prevention and accessibility are separate questions.

## Baseline/candidate and evidence qualifications

The `web/app.mjs` handler code matches across both pinned revisions; `web/analysis.mjs` differs in provider failure handling and validation, which affects which reports settle successfully. The harness used the available checkout's real serializers with deterministic local reports and synthetic valid hybrid reports; the old-revision network failure semantics were **not** exercised. Thus the stale-export race is directly observed for extracted handlers, while actual DOM/user-click activation and native download bytes remain inferred from synchronous source calls.

The JSON records exact UTF-8 bytes by representing the full JS string and its byte length/hash. To recreate a payload, read its `exports[].bytes` as a Unicode string and encode as UTF-8 without added newline; the JSON export itself adds its own trailing newline. No stored-grid export or report sink is conflated.

## Follow-up boundaries

Distinct, adjacent canonical operator prompts:

1. `07-fu-history-export-interleave-followup-json-md-click-order.md` — download/status callback microtasks and successive clicks.
2. `07-fu-history-export-interleave-followup-unicode-byte-oracle.md` — Unicode and escaping byte-level independent oracle.
3. `07-fu-history-export-interleave-followup-pending-disabled-seam.md` — DOM disabled state versus programmatic handler guard.

Check current OCP state before retrying any ambiguous native dispatch; never duplicate or replay without receipt evidence.

### Native operator receipt (2026-11-21)

The one canonical `chatgpt-ops run` call admitted three distinct OCP tasks. Its first two sends returned `dispatch admission lock is busy` (process exit 1); OCP shows both **queued**, without target receipts:

- `DIALECTIC-GRID-07-FU-HISTORY-EXPORT-INTERLEAVE-FOLLOWUP-JSON-MD-20261121-7F8785` — queued.
- `DIALECTIC-GRID-07-FU-HISTORY-EXPORT-INTERLEAVE-FOLLOWUP-UNICODE-20261121-DA6383` — queued.

The third send returned `sent c3481 @projmgrauth -> running`, and OCP confirms `DIALECTIC-GRID-07-FU-HISTORY-EXPORT-INTERLEAVE-FOLLOWUP-PENDING-20261121-6CD252` **running**, dispatch attempt `6191d4d3e65648f88f47b1440cd4dac1`. No retry attempted. The first two remain actionable canonical queued tasks, not completed dispatches.
