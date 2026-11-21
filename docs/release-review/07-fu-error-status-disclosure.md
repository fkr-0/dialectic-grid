# DG07-FU HTTP error-status disclosure (2026-11-20)

- OCP: `DIALECTIC-GRID-DG07-FU-ERROR-STATUS-DISCLOSURE-20261120-20261120-30BA50`
- Parent: `DIALECTIC-GRID-07-FU-ENVELOPE-SHAPE-20261120-C-20261120-624BD7`
- Source checkout (read only): `/home/user/code/dialectic-grid`
- Isolated managed worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-77b33b36`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Comparative branch: `agent/dg-040-web-analysis` (`7f07e44`)
- Scope: host-only, no real endpoint, no source edits, no stream-budget ownership.

## Reproduction

Commands (working directory: isolated worktree):

1. `git status --short --branch` → detached clean baseline before probe.
2. `rg -n 'analyzeGrid|providerError|response\\.text|fetch\\(' web src packages tests 2>/dev/null | head -100`
3. `nl -ba web/analysis.mjs | sed -n '450,690p'`
4. `nl -ba web/app.mjs | sed -n '420,475p'`
5. `git show agent/dg-040-web-analysis:web/analysis.mjs | sed -n '575,645p'`
6. `node --test tests/07_fu_error_status_disclosure.test.mjs` → **8 passed, 0 failed** (initial test fixture had invalid `localReport` and failed 7/8; repaired fixture and re-ran).
7. `node --test tests/web_core.mjs` → **24 passed, 0 failed**.
8. `chatgpt-ops status` → native operator healthy, fleet five 8–9-tab windows, 12 generating in fresh semantic observation, memory ~60.5%, 11 running OCP tasks; inspect again immediately before dispatch.

All fetch operations are injected fakes using `https://fake.invalid/v1`; no network requests.

## Exact fake-fetch results

| Case | status | response.text calls | observed error |
| --- | --- | ---: | --- |
| JSON body with embedded test credential | 401 | 1 | `AI endpoint failed with HTTP 401: {"error":{"message":"secret-token-should-not-appear"}}` |
| Missing status property | undefined | 1 | `AI endpoint failed with HTTP undefined: private detail` |
| Non-numeric status | `token-in-status` | 1 | `AI endpoint failed with HTTP token-in-status: opaque` |
| text rejects | 503 | 1 | `AI endpoint failed with HTTP 503` |
| text absent | 429 | 0 | `AI endpoint failed with HTTP 429` |
| null response | undefined | 0 | `AI endpoint failed with HTTP undefined` |
| Long body (2000+ chars) | 500 | 1 | message includes `SENSITIVE-` prefix, bounded to under 300 characters |
| analyzeGrid failure | 403 | 1 | rejection includes `private-error-secret`; subsequent independent local JSON and Markdown reports exclude it |

These are **character** excerpts; `excerpt(..., 240)` does not establish a byte budget and does not sanitize secrets.

## Disclosure pathway and source lines

- `web/analysis.mjs:601-625`: fetch, `!response?.ok`, unconditional attempt at `response.text()`, body excerpt and interpolated `response?.status`. No numeric status validation. `response.text` is skipped only when response is null or text isn't callable (call throws inside try).
- `web/analysis.mjs:629-634`: catch transforms AbortError only; other errors forwarded verbatim.
- `web/analysis.mjs:477-524`: `analyzeGrid` awaits the provider directly at line 522; throws without constructing a returned report or `providerError` field.
- `web/app.mjs:439-456`: `runAnalysis` catches and exposes `error.message` in a UI status (`textContent` status rendering should be independently confirmed, but the message disclosure is certain).
- `web/app.mjs:459-469`: export buttons use the last assigned `analysisReport`, not the rejected provider error.
- `web/analysis.mjs:643-649,715-730`: JSON serializes a **successful** report; Markdown includes `semanticProvider` only if populated. Neither constructs `providerError`.
- `web/analysis.mjs:559-578`: success parser/content extraction is distinct from this HTTP error path.
- Comparative `agent/dg-040-web-analysis` retains `response.text()` and body interpolation in its HTTP error branch (same flaw), despite changes to successful-response byte budget.

## Minimal corrective contract

1. In `!response?.ok`, **do not call `response.text()` or `response.json()`**. This prevents logging/throwing externally controlled error bodies and avoids reading huge bodies at all.
2. Accept status only if `Number.isInteger(response?.status) && response.status >= 100 && response.status <= 599`; otherwise omit it, e.g. `AI endpoint request failed`. For a valid status: `AI endpoint failed with HTTP 401`.
3. Do not reflect response.statusText, response.url, server error JSON, headers or arbitrary object values. Preserve AbortError timeout contract.
4. Add tests asserting `text` **zero calls**, absent/out-of-range/fractional/status strings get generic safe error, secrets absent from caught errors and UI, and successful reports still serialize unchanged.
5. Distinguish HTTP error status disclosure work from pre-existing `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-BYTE-BUDGET-20261120-6229DC` (byte-budget lane), timeout/cancel and Unicode parity follow-ups. No stream-budget implementation is claimed.

## Remaining acceptance and follow-up boundaries

Follow-up 1: independent UI status sink and previous-successful-report retention under failure.
Follow-up 2: status type/proxy/getter adversarial normalization, without touching response stream framing.
Follow-up 3: report serialization and the contract between error objects and provider fallback, avoiding duplicate byte-budget work.

Three narrowly scoped ChatGPT ABC prompts were submitted using native `chatgpt-ops run ... --project dialectic-grid` after checking project task state and fleet capacity. The immediate pre-dispatch `chatgpt-ops status` snapshot showed admission `allowed: false`, `concurrent_window_cap: 0` at 66.90% memory; explicit native `run` nevertheless accepted/delivered each through its own physical-capacity checks. No manual browser or fallback dispatch was used. `chatgpt-ops ps --project dialectic-grid --json` confirmed all three `running`:

| Ref | OCP task | Independent deliverable |
| --- | --- | --- |
| `e05e4` | `DIALECTIC-GRID-20261120-DG07-ERROR-UI-SINK-20261120-5E6F86` | `docs/release-review/07-fu-ui-sink-retention.md` |
| `3ff8f` | `DIALECTIC-GRID-20261120-DG07-ERROR-STATUS-SHAPE-20261120-613ECD` | `docs/release-review/07-fu-status-shape.md` |
| `2f0f3` | `DIALECTIC-GRID-20261120-DG07-ERROR-REPORT-BOUNDARY-20261120-C7D9F2` | `docs/release-review/07-fu-report-boundary.md` |

Operator receipt verifies dispatch, **not worker completion**; their documents and tests require later independent review. No other source file is modified.
