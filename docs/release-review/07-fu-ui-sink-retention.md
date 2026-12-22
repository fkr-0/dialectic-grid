# DG07-ENV-ERROR-UI-SINK-20261120-C — host-only UI disclosure / retention

## Identity and boundaries

- OCP: `DIALECTIC-GRID-20261120-DG07-ERROR-UI-SINK-20261120-5E6F86`
- Baseline: `25b4265`; comparison: `agent/dg-040-web-analysis` / `7f07e44`.
- Isolated review worktree `agent/dg07-ui-sink-retention-5e6f86`; fake fetch only. No real endpoints, source edits, deployment or device operations.
- Test runs the *actual extracted app function declarations* in a minimal VM DOM facade and imports the real `web/analysis.mjs`. This checks the relevant UI state and serialization paths, not full browser layout or real network transport.

## Source-backed findings

1. **HTTP error body disclosed to visible status (baseline).** `web/analysis.mjs:618-625` reads `response.text()`, truncates to 240 characters using `excerpt`, and concatenates that detail into an exception message. `web/app.mjs:439-455` forwards `error.message` as `Analysis failed: …` to `status`; `web/app.mjs:30-34` sets `#status.textContent`. This is **data disclosure**, not HTML execution, but no redaction or content-type check occurs. The prefix of secrets in a provider error body is visible.
2. **Failed second run retains previous successful hybrid report (baseline).** `web/app.mjs:444-445` only overwrites `analysisReport` on successful completion. The `catch` at 452-453 does not reset it or call `renderAnalysis`. `web/app.mjs:359-373,416-430` renders prior semantic content and disables export only when `!analysisReport`; `web/app.mjs:459-469` exports the existing report unchanged in JSON and Markdown. `web/analysis.mjs:477-524` rejects provider failure instead of returning a new local report. Subsequent errors therefore leave old content and both export buttons available.
3. **Explicit mutation invalidates correctly.** `web/app.mjs:434-437` resets report and rerenders; examples include save at `650-652` and import at `719-724`. Distinguish this from failure of a new analysis attempt.
4. **Comparison branch changes failure policy.** `git diff 25b4265 7f07e44 -- web/analysis.mjs` shows `7f07e44` catches provider exceptions inside `analyzeGrid`, assigns a generic `providerError`, nulls `semanticProvider` and switches mode to `local` (comparison lines approximately 523-534). That suppresses the HTTP secret in the standard runAnalysis error path and overwrites the prior hybrid report with local-only data. The comparison does **not** modify `web/app.mjs` or present the generic providerError in the UI; the successful local status may conceal that the API request failed. These comparison-branch implications are source-derived and not separately executed by the six baseline tests.

## Exact isolated outcomes

| Case | Fake response sequence | Observed UI / export |
|---|---|---|
| 1 | HTTP 401 `server_secret=ALPHA_TOKEN` | `#status`: `Analysis failed: AI endpoint failed with HTTP 401: server_secret=ALPHA_TOKEN`; `kind=error`, no report |
| 2 | HTTP 500 `<img src=x onerror=alert(1)>` | Literal markup appears in `textContent`, no parsed child nodes |
| 3 | HTTP 429 `TOKEN_PREFIX_` + 600 `Z` | Prefix visible; status length under 310 chars; truncated suffix |
| 4 | HTTP 200 `SAFE_SUCCESS`, then 503 `LEAK_BETA` | Error text exposes `LEAK_BETA`; prior semantic summary still `SAFE_SUCCESS`; both export buttons enabled; JSON and Markdown contain `SAFE_SUCCESS` |
| 5 | HTTP 200 `SAFE_SUCCESS`, then rejected fetch `NETWORK_SENTINEL` | Error visible; JSON and Markdown still contain `SAFE_SUCCESS` |
| 6 | HTTP 200 `SAFE_SUCCESS`, then explicit `invalidateAnalysis()` | Report null, both export buttons disabled, invoking handlers produces no Blob |

## Commands

- `node --test tests/07_fu_ui_sink_retention.test.mjs` — **PASS 6/6** (after fixing a harness-only missing `statusElement`; initial attempt 0/6).
- `node --test tests/web_core.mjs` — **PASS 24/24**.

## Minimal proposed remedy (not implemented)

1. At the HTTP boundary, use a fixed provider failure string containing only a validated status code; do not interpolate body text or arbitrary transport exception messages into UI, logs or exported reports. Keep diagnostic details in explicitly safe, redacted, bounded channels only.
2. At `runAnalysis` start, clear or mark the previous report stale while disabling exports; on failure either keep it clearly *marked as previous run* with explicit export semantics, or clear it. On success bind report and UI to the same monotonically increasing run ID to prevent out-of-order request completion from restoring obsolete data.
3. If adopting the `7f07e44` local fallback, surface generic `providerError` visibly and mark the result **local-only** rather than claiming a successful API supplement; separately verify JSON and Markdown provenance/mode.

## Overlap and follow-ups

- Existing DG07 envelope/error-status lanes cover sanitization and body limits; this review uniquely verifies actual `app.mjs` status sink and both export behaviors. It does not duplicate Unicode, byte-budget, timeout/cancel or multipart-content studies.
- Independent follow-ups: (A) UI state/run-epoch concurrency falsification; (B) comparison-branch local fallback UI and export provenance; (C) secret/no-HTML boundary + accessibility/status surface. No competing source edits authorized.
- Fleet admission at check: `chatgpt-ops status` reports `allowed=false`, host memory 75.91% against 66% ceiling. Do not force dispatch or grow tabs. Three uniquely scoped prompt files are staged for operator admission when capacity is healthy.
