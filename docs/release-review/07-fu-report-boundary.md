# DG07 error report / serialization boundary

- OCP: `DIALECTIC-GRID-20261120-DG07-ERROR-REPORT-BOUNDARY-20261120-C7D9F2`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Compared implementation: `7f07e44`; this worktree remains pinned to baseline.
- No production source changes; seven isolated fake-fetch/callback assertions.

## Source evidence and boundary

1. `web/analysis.mjs:477-524`: each invocation constructs a fresh local report, initializing `semanticProvider: null` at line 517; the awaited provider call at 522 throws to the caller rather than returning a partial report. The fixed report object contains no `providerError` property.
2. `web/analysis.mjs:618-635`: non-OK HTTP includes status and an excerpt of response body in a thrown Error (lines 618-625); transport errors are rethrown, AbortError is rewritten to timeout. Callback-supplied Errors and even rejected primitives are not captured as report data.
3. `web/app.mjs:434-456`: `invalidateAnalysis` explicitly clears retained state; a successful `await analyzeGrid` assigns the new report at 444. On failure, line 453 renders `error.message` through `status` **without clearing the previous analysisReport**. This is UI-only error disclosure; an earlier successful report remains exportable until invalidation or successful replacement.
4. `web/app.mjs:459-468`: export callbacks serialize the retained `analysisReport`, not the failure/error/status variable. `web/analysis.mjs:643-649` validates schema and exports JSON or Markdown.
5. `web/analysis.mjs:715-725`: Markdown renders populated `semanticProvider` content; JSON includes the same sanitized semantic provider object. Provider results are sanitized to a fixed six-key object at `web/analysis.mjs:461-475`, excluding an injected `providerError` key.
6. The compared implementation alters parsing and transport budgets in `web/analysis.mjs` only (42-line delta); the app assignment/catch/export boundary remains the baseline behavior. No claim of comprehensive implementation-branch E2E testing is made here.

## Exact observed tests

| Case | Injection | Observable result |
|---|---|---|
| 1 | 503 response with `PRIVATE_UI_ONLY_503` | analyzeGrid rejects `HTTP 503: PRIVATE_UI_ONLY_503`; no report returned; both serializers reject undefined |
| 2 | fake fetch throws `PRIVATE_PROXY_FAILURE` | rejection preserves text; later local JSON/Markdown contain neither token nor `providerError` |
| 3 | injected provider callback throws string `RAW_CALLBACK_TOKEN` | promise rejects with the identical primitive; no generated `providerError` |
| 4 | success envelope contains JSON string instead of object | rejects `invalid analysis object`; next local run has `semanticProvider: null` and mode local |
| 5 | first run rejects, second accepts provider response | second semantic summary `Safe result`; neither export contains first error |
| 6 | accepted semantic object contains `providerError: PRIVATE_INJECTED_ERROR` | fixed sanitizer drops key and value; neither export leaks it |
| 7 | accepted semantic summary `VISIBLE_SEMANTIC_SUMMARY` | **both** JSON and Markdown intentionally contain accepted semantic content |

Commands and exact results on baseline:

- `node --test tests/07_fu_report_boundary.test.mjs` — exit 0; 7 passed, 0 failed.
- `node --test tests/web_core.mjs` — exit 0; 24 passed, 0 failed.

## Falsification verdict / minimal proposal

**No observed failed-transport error-to-report serialization.** Provider rejection does not produce a report. The UI does display provider error messages, including HTTP response excerpts. This is a separate UI disclosure surface, not a report-field leak. A prior successful report persists through a failed attempt and remains exportable; this is not a fresh failed-run report. Consider explicitly clearing `analysisReport` on the failure path (or labelling the retained report as prior-result), if stale export is undesirable. Consider generic UI failure messages if endpoint details are not intended for display.

**Boundary caveat:** an otherwise successful provider can put arbitrary text in allowed semantic summary/list fields, which both serializers will export. An error-looking string inside accepted semantic content is semantically untrusted model content, not a captured transport error.

## Overlap assessment

- Multipart discriminators / transport-shape follow-ups own envelope parsing, refusal parts and concatenation, not retained report state.
- HTTP error-status/UI-sink follow-ups own precise status normalization and UI rendering; this task supplies only the report-vs-UI contrast.
- Response-size, Unicode, timeout/cancel tasks own bounded reading, Unicode and cancellation; no claims about those behaviors here.
- Suggested follow-ups: independent DOM stale-export check, structured error-like values at proxy/callback boundary, and compare branch parity of report serializers. Each should own a separate test/report artifact rather than editing sources.
