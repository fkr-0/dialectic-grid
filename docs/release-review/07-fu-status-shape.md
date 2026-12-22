# DG07 – fake HTTP status normalization falsification

- Durable investigation: DG07-ENV-ERROR-STATUS-SHAPE-20261120-C
- Parent: DIALECTIC-GRID-DG07-FU-ERROR-STATUS-DISCLOSURE-20261120-20261120-30BA50
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a` (source read only)
- Comparison: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (`agent/dg-040-web-analysis`, read only)
- Environment: host-only Node, synthesized fetch responses; no network endpoints.

## Exact source boundaries

- `web/analysis.mjs:590-602`: injected `fetchImpl` and URL/model/timeouts.
- `web/analysis.mjs:612-629`: fetch and `if (!response?.ok)` (getter can throw before body).
- `web/analysis.mjs:630-636`: one `response.text()` read inside a swallowing catch, then unguarded `response?.status` concatenation (getters and coercion can throw).
- `web/analysis.mjs:638-642`: successful body handling (outside current status inquiry).
- `web/analysis.mjs:643-647`: top-level catch only normalizes errors with `name === "AbortError"`; otherwise rethrows.
- `web/app.mjs:439-456`: `runAnalysis` assigns `analysisReport` only after successful `await analyzeGrid`, exposes `Analysis failed: ${error.message}` via `status`, re-enables button in finally. The prior report is not cleared by the catch.
- `web/app.mjs:434-437`: `invalidateAnalysis` explicitly clears previous report, but `runAnalysis` does not invoke it.

## Fake-fetch test matrix

The test isolates the exact comparison module using `git show 7f07e44:web/analysis.mjs`; it does not test or mutate the baseline module.

| Input | Observable error | fetch calls | text calls |
|---|---|---:|---:|
| `status: NaN` | `Error: AI endpoint failed with HTTP NaN` | 1 | 1 |
| `status: Infinity` | `Error: AI endpoint failed with HTTP Infinity` | 1 | 1 |
| `status: -1` | `Error: AI endpoint failed with HTTP -1` | 1 | 1 |
| `status: 0` | `Error: AI endpoint failed with HTTP 0` | 1 | 1 |
| `status: 600` | `Error: AI endpoint failed with HTTP 600` | 1 | 1 |
| `status: 418.5` | `Error: AI endpoint failed with HTTP 418.5` | 1 | 1 |
| `status: "401"` | `Error: AI endpoint failed with HTTP 401` | 1 | 1 |
| `status: {toString() { return "SECRET-STATUS" }}` | `Error: AI endpoint failed with HTTP SECRET-STATUS` | 1 | 1 |
| `status` getter throws | `TypeError: status getter fault` | 1 | 1 |
| `ok` getter throws | `TypeError: ok getter fault` | 1 | 0 |
| Proxy `status` trap throws | `RangeError: proxy status trap` | 1 | 1 |
| `text()` throws | `Error: AI endpoint failed with HTTP 503` | 1 | 1 |
| `response = null` | `Error: AI endpoint failed with HTTP undefined` | 1 | 0 |
| `status.toString()` throws | `SyntaxError: coercion fault` | 1 | 1 |

These are exact observed Node assertions, not hypotheses. In the real browser, `Response.status` is a number; these malformed shapes are injected transport contract tests.

## Minimal proposed contract (not implemented)

1. After a response is received, treat `status` as valid **only if** `typeof status === "number"`, `Number.isInteger(status)`, and `status >= 100 && status <= 599`. Do not coerce strings or objects, do not invoke `toString` on a status object.
2. Isolate `response.status` property access in its own `try` boundary, including Proxy getter errors; use a fixed `unknown status` fallback for missing/malformed values. Similarly classify `ok` getter failure as malformed response.
3. Preserve the existing at-most-once error-body read contract; body-read exceptions should not obscure a valid HTTP status. Any body excerpt must be independently sanitized, bounded, and considered untrusted.
4. UI must distinguish transport failure from a prior successful result and either invalidate or clearly mark retained analysis as stale; handle non-Error rejected values safely.

## Overlap / ownership

- This task owns **only** `tests/07_fu_status_shape.test.mjs` and this report; no production source changes.
- Existing parallel lanes: byte-budget, Unicode normalization, timeout/abort and HTTP error UI sink/stale-report retention. This report records the latter seam but does not implement it.
- Proposed distinct follow-ups: numeric-only HTTP status accessor, independent cross-realm/error-object falsification, and UI stale-report state integration. Each must inspect existing OCP task identities before dispatch and avoid overlapping active ownership.

## Verification

- `node --test tests/07_fu_status_shape.test.mjs`: PASS 14/14, 0 failed.
- `node --test tests/web_core.mjs`: PASS 24/24, 0 failed.
- No endpoints or deployment actions; both commands executed in the isolated worktree.
