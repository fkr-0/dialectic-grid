# DG07 pre-export status precedence — host-only falsification

Canonical task: DIALECTIC-GRID-07-FU-PREEXPORT-STATUS-ARBITRATION-4BB2C1-PROMPT-20261121-8BAA47.

## Scope and provenance

- Pinned baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a; candidate: 7f07e44 (the relevant app functions are identical by direct git-show comparison).
- The named parent evidence `docs/release-review/07-fu-history-error-preexport-verification.md` was absent from this pinned worktree; no claim to have read it.
- Adjacent host-only executable harness: `07-fu-preexport-status-precedence-4bb2c1.mjs`.
- Harness SHA256: `c23ca6162f0961929e02446661a5e32fd81302f380d056dc1f8106e917728f14`.
- Execution: `node docs/release-review/07-fu-preexport-status-precedence-4bb2c1.mjs`, exit 0, four cases.

## Exact observed status chronology

Every case begins:

1. `info:Analyzing the current argument grid…`
2. `good:Local explainable argument analysis completed.`
3. `info:Analyzing the current argument grid…`
4. `error:Analysis failed: deferred provider failure`

The subsequent export statuses are:

| Case | Fifth status | Sixth status | Download payload bytes |
|---|---|---|---|
| JSON | `good:Structured argument-analysis JSON exported.` | — | JSON 4899 |
| Markdown | `good:Readable argument-analysis report exported.` | — | Markdown 2041 |
| JSON → Markdown | JSON success | Markdown success | 4899, 2041 |
| Markdown → JSON | Markdown success | JSON success | 2041, 4899 |

The first local `analyzeGrid` result is authentic. The second call uses a real deferred Promise returned by a hybrid provider; rejection occurs after the call has started. Both serializers are the real exports of `web/analysis.mjs`. Identity assertion proves that the retained report is exactly the first successful report in all cases.

## Source attribution and interpretation

- `web/app.mjs:34-38`: status text and `dataset.kind` are overwritten without provenance tracking.
- `web/app.mjs:439-456`: `runAnalysis` assigns `analysisReport` only after awaited success; on rejection catch changes status but retains prior report.
- `web/app.mjs:459-468`: both export functions use non-null retained report and then unconditionally mark status `good`.
- `web/analysis.mjs:477-525`: the deferred provider is awaited after local report construction.
- `web/analysis.mjs:643-648`: real JSON/Markdown serializers validate report schema and serialize.

Observed: stale report identity, authentic exports, and status precedence for the four sequences. Inferred from source (not browser-tested): the visible DOM status element likewise ends in success, masking the preceding run failure. The harness replaces UI status and Blob download with event-recording seams, so it does **not** verify browser rendering or actual filesystem download.

## Operator follow-ups

Three independently owned prompt files were created and canonical `chatgpt-ops run` was attempted:

1. `preexport-status-deferred-rejection-verify-4bb2c1-a.md`: rejection timing and button/finally sequence. Operator error: ABC fleet slot 2 required one safe target removal, zero non-active targets safely recyclable.
2. `preexport-status-export-identity-4bb2c1-b.md`: report identity and payload provenance. Same safe-removal error.
3. `preexport-status-rendered-precedence-4bb2c1-c.md`: status text/dataset chronology. Operator error: dispatch admission lock busy.

No dispatch success or running child receipt was observed. Do not assume delivery and do not retry blindly. Inspect exact OCP tasks/attempt events and available fleet capacity before any authorized retry.

## Suggested behavior contract

The app should distinguish *export of a retained earlier report* from *success of the latest analysis attempt*. Whether to retain the prior report after a failed reanalysis is a product policy decision; a reliable correction must ensure an export success notice does not silently erase the latest analysis failure provenance.
