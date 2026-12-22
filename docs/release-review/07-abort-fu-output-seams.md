# DG07 — Error privacy across output seams

OCP: `DIALECTIC-GRID-07-ABORT-FU-OUTPUT-SEAMS-20261120-A6047B`  
Inner identity: `DG07-ERROR-PRIVACY-OUTPUT-20261120-C`  
Baseline: `25b4265`; tested candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.  
Scope: HOST ONLY; isolated managed worktree, no source changes or network requests.

## Verdict

**Conditional pass for failed-provider reports; direct provider API leaks error-body data in thrown Error.message.** The catch in `analyzeGrid` is the confidentiality boundary. This is not a guarantee that callers invoking `provider.analyze` directly, logging exceptions, or displaying unrelated thrown errors are safe.

The requested prior report `docs/release-review/07-abort-fu-error-privacy.md` was absent from candidate and baseline Git trees in the isolated worktree; no claims from it were adopted.

## Propagation trace

1. `web/analysis.mjs` `createOpenAICompatibleProvider().analyze`: non-OK `response.text()` is excerpted (240 chars) and appended to an exception including HTTP status. Synthetic secrets in the response body therefore **appear in the direct exception**.
2. `analyzeGrid`: awaits `provider.analyze` inside try/catch. On exception it sets `semanticProvider=null`, `engine.mode="local"`, and fixed-category `providerError` without copying `error.message`. This was verified for 401/403/429/500.
3. `analysisReportToJson` serializes the entire report; no failed-provider body appeared because the report did not store it. `analysisReportToMarkdown` emits local findings and optional semantic-provider content, not `providerError`.
4. `web/app.mjs` `renderAnalysis` displays report summary/local findings and successful semantic results with `textContent`/generated DOM nodes. It does not display `providerError` on failed providers. `runAnalysis` displays `error.message` for **outer** failures, a separate untested error-privacy surface.

## Leak matrix: body-only synthetic secrets

| Failure | Direct `provider.analyze` error | `analyzeGrid` report | JSON | Markdown | UI report consumption |
|---|---|---|---|---|---|
| HTTP 401 | LEAK | CLEAN | CLEAN | CLEAN | No failed-provider detail rendering |
| HTTP 403 | LEAK | CLEAN | CLEAN | CLEAN | No failed-provider detail rendering |
| HTTP 429 | LEAK | CLEAN | CLEAN | CLEAN | No failed-provider detail rendering |
| HTTP 500 | LEAK | CLEAN | CLEAN | CLEAN | No failed-provider detail rendering |

"CLEAN" means the specific response-body marker is absent, **not** that all possible secrets or hostile provider output are scrubbed. UI conclusions here are static call-path observations; no browser test was conducted.

## Reproduce without network

Run from the candidate repository root with Node.js. This test injects `fetchImpl`; `example.invalid` is never contacted.

~~~sh
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import {
  createOpenAICompatibleProvider, analyzeGrid,
  analysisReportToJson, analysisReportToMarkdown
} from './web/analysis.mjs';

const snapshot = {
  title: 'Public', rows: 1, columns: 1, revision: 0,
  cells: [{
    thesis: 'A position should be tested.',
    antithesis: 'A counterposition is present.',
    synthesis: 'Both can be examined.'
  }]
};
for (const status of [401, 403, 429, 500]) {
  const secret = 'SYNTHETIC_SECRET_' + status + '_XYZ';
  const provider = createOpenAICompatibleProvider({
    endpoint: 'https://example.invalid/v1',
    model: 'fake', apiKey: 'FAKE',
    fetchImpl: async () => ({
      ok: false, status, text: async () => secret
    })
  });
  let thrown = '';
  try {
    await provider.analyze({
      snapshot, localReport: {summary: '', totals: {}, cells: []}
    });
  } catch (error) {
    thrown = error.message;
  }
  assert.ok(thrown.includes(secret), 'direct error leak expected');
  const report = await analyzeGrid(snapshot, {
    provider, now: () => 'fixed'
  });
  assert.equal(report.engine.mode, 'local');
  assert.equal(report.semanticProvider, null);
  for (const surface of [
    JSON.stringify(report),
    analysisReportToJson(report),
    analysisReportToMarkdown(report),
    report.providerError,
    report.summary
  ]) {
    assert.ok(!surface.includes(secret), 'secret reached report');
  }
  console.log(status, 'direct=LEAK', 'report/json/markdown=CLEAN');
}
JS
~~~

Observed execution: exit `0`, four rows, each `direct=LEAK report/json/markdown=CLEAN`.

## Named gaps

- Direct provider exceptions can be logged by other callers; truncate is **not** redaction.
- No dynamic UI/browser run. `runAnalysis` exposes arbitrary exception messages from errors outside the provider catch, including configuration/setup failures.
- A *successful* provider response can echo a secret into `semanticProvider.summary` or array entries; these intentionally propagate into JSON, Markdown and UI. The sanitizer constrains shape/length, not sensitive values.
- Locally entered secrets in snapshot title/cell text also intentionally appear in reports/exports and provider prompts.
- Non-OK body streams that never resolve, read rejection/abort ordering and unusually large bodies need independent tests; a `response.text()` read precedes throw and can delay error handling.
- Privacy assertion covers the body marker only; status, timing, endpoint, metadata and logs were not audited.
- Baseline-versus-candidate behavioral comparison not completed; only candidate tested. The missing prior-review file prevents reconciliation.

## Recommendation

**Keep report-path fail-closed fallback, but eliminate response-body text from provider exceptions at its source** (retain only bounded status/category). Add regression tests for 401/403/429/500 at direct API, report, export and UI seams. Explicitly document that successful semantic content and user-entered grid text are exportable, and decide whether UI must show a generic failure status. Independently test response streaming and outer UI failure handling. No source change performed in this task.
