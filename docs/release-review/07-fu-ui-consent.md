# Lane 07 follow-up — UI consent and egress integration review

- OCP task: DIALECTIC-GRID-07-FOLLOWUP-UI-CONSENT-20261120-D695C1
- Catalog prompt: dialectic-grid-07-followup-ui-consent-20261120-d695c1
- Parent: DIALECTIC-GRID-07-WEB-ANALYSIS-20261120-93D39A
- Candidate branch: agent/dg-040-web-analysis
- Inspected commit: 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5
- Worktree: isolated managed worktree; clean at inspection. Original main checkout's unrelated dirty files were preserved.
- Scope: read-only integration review of web/app.mjs and web/index.html plus the existing provider contract in web/analysis.mjs. No lane-07 or lane-08 source edits; no live provider calls.

## Verdict

**Consent gate: not present.** Selecting “Local + OpenAI-compatible API” only reveals the API fields. The Run button is renamed “Run local + API analysis”; pressing it invokes `runAnalysis()`, which immediately constructs the provider and calls `analyzeGrid()`. There is no separate confirmation, consent record, endpoint-specific acknowledgement, or revocation state. The UI help text is informative, but it is not a positive opt-in step.

**Egress: full grid snapshot plus derived local baseline.** The provider prompt serializes `JSON.stringify(snapshot)` under `GRID:`, then serializes a derived `LOCAL BASELINE:` containing summary, totals, and per-cell coordinate/strength/structure/fallacies. The snapshot includes grid title, rows, columns, revision, and every cell's thesis/antithesis/synthesis text (including blank cell records). It does not serialize the provenance chain through this prompt path. The browser POSTs directly to the configured endpoint normalized to `/chat/completions`; the API key, when nonempty, is sent as `Authorization: Bearer …`.

**Key persistence: mostly session-memory only, but not cleared on local switch.** The API key is read from the input at provider construction. No code path found writes it to localStorage, sessionStorage, grid recovery, or export. However, switching back to Local only hides the API fields; the password input's value remains in the DOM and can be reused if API mode is selected again. Reload clears the non-persisted input. Endpoint/model values also remain in their controls while the page is open.

**Endpoint wording: incomplete.** The help text says API mode sends current grid text and local baseline to the configured endpoint and that the key stays in page memory. It does not identify the actual destination origin/model at confirmation time, explain that all cell text and derived per-cell analysis are sent, or ask the user to approve that disclosure. HTTPS is required except loopback HTTP; endpoint userinfo/query/fragment are rejected. This is input validation, not destination consent.

**UI error reporting: remote failure is masked.** `analyzeGrid()` catches provider errors, preserves local analysis, sets `report.providerError`, and switches the report mode to local. The UI renderer never displays `providerError`. `runAnalysis()` therefore reports “Local explainable argument analysis completed.” as a success even after an API request failed. A provider-construction validation error is shown through the catch path, but transport/HTTP/parse failures are not.

**DOM rendering: no direct HTML sink found in the reviewed web UI.** Search of `web/` found no `innerHTML`, `outerHTML`, `insertAdjacentHTML`, or `document.write`. Provider summary, arrays, labels and serialized objects are inserted using `textContent` on newly created nodes; lists are built with `createElement`/append. This is a positive source-level result, not a substitute for a malicious-string browser regression.

## Evidence map

| Evidence | Observation |
|---|---|
| `web/index.html:184-199` | API mode option; endpoint/model/key inputs; explanatory help text only. No consent dialog/control. |
| `web/app.mjs:327-334` | Provider constructed from endpoint/model/key input values. |
| `web/app.mjs:336-340` | Mode change only toggles hidden API fields and button text. No confirmation and no key clearing. |
| `web/app.mjs:439-457` | Run action calls `analyzeGrid(workspace.snapshot(), { provider: analysisProvider() })`; the API call begins from this action. |
| `web/app.mjs:359-430` | Provider-controlled values rendered with `textContent`; no HTML parsing sink in this rendering path. |
| `web/analysis.mjs:539-548` | Endpoint validation and normalization; HTTPS except loopback HTTP; rejects userinfo/query/fragment. |
| `web/analysis.mjs:550-570` | Prompt contains full serialized snapshot plus derived local baseline. |
| `web/analysis.mjs:612-630` | Direct POST; optional bearer Authorization header; request body contains model and prompt. |
| `web/analysis.mjs:531-534` | Provider failure stored in `report.providerError`, local mode retained. |
| `web/app.mjs:439-457` | UI success branch checks only `engine.mode`; it does not surface `providerError`. |
| `web/app.mjs:486-493, 777-789` | Grid recovery uses localStorage; no API key/endpoint/model write observed. |
| `web/app.mjs:47-59` | sessionStorage stores only the per-session actor ID in this code path. |

## Minimal reproducible UI tests

Run against the built-in static app with a local mock endpoint only. Do not use a real provider or real credential. A minimal mock should accept POST, record headers/body, and return a valid OpenAI-compatible response; provide alternate routes/modes for 503 and hostile text. Configure the API endpoint as loopback HTTP (the only permitted HTTP case).

1. **Local-only negative control**
   - Load a fresh page; leave Analysis mode = Local.
   - Use DevTools Network with Preserve log and filter `chat/completions`.
   - Click “Run local analysis”.
   - Expected: zero requests to any provider endpoint.

2. **Consent bypass reproduction**
   - Set endpoint to the local mock, model to `test-model`, and key to `synthetic-only`.
   - Select “Local + OpenAI-compatible API”; do not accept any dialog (none is currently shown).
   - Click “Run local + API analysis”.
   - Observed: one POST is issued immediately, without a separate confirmation.
   - Inspect request: URL ends in `/chat/completions`; Authorization is `Bearer synthetic-only`; JSON user content contains `GRID:` snapshot and `LOCAL BASELINE:` derived report.

3. **Local switch / key retention**
   - After entering the synthetic key, switch mode back to Local.
   - Inspect `document.querySelector('#analysis-api-key').value`.
   - Observed: the value remains populated while the field is hidden. Reloading the page clears it because no persistence path was found.
   - Expected patch behavior: revoking remote mode clears the key field and invalidates consent; changing endpoint/model requires a new confirmation.

4. **Remote error visibility**
   - Configure the mock to return HTTP 503 or reject the request.
   - Click the API analysis action.
   - Observed: deterministic local analysis is retained, but the status says “Local explainable argument analysis completed.”; `providerError` is not rendered.
   - Expected: visible, accessible warning that remote analysis failed and local-only results were retained; do not expose raw response bodies, exception text, or credentials.

5. **Provider text is inert**
   - Have the mock return a valid schema whose summary and array entries contain strings such as `<img src=x onerror=alert(1)>` and `<svg onload=alert(1)>`.
   - Expected from current source: strings appear literally as text; no corresponding img/svg element is created and no handler executes. Add a DOM-level regression that asserts this rather than relying only on visual inspection.

## Precise lane 08 patch request

1. Add a clear remote-disclosure step before the first remote request. State the configured endpoint origin/path and model, that the browser sends the complete grid snapshot (title, dimensions, revision and all cell text) plus derived local analysis, and that the API key is sent to that endpoint in an Authorization header. Require a positive confirmation; changing endpoint/model invalidates it. Merely selecting API mode must never send.
2. Treat switching back to Local as revocation: clear the API-key input, clear any consent state, and ensure the next API attempt requires a fresh confirmation. Keep credentials out of storage, exports, reports and logs.
3. Keep endpoint validation, but show the normalized destination clearly and do not imply that HTTPS validation is equivalent to trust in the endpoint.
4. Surface `providerError` as an accessible warning while retaining local results. Use bounded generic wording and never expose provider response bodies or secrets. Do not announce remote success when the remote supplement failed.
5. Preserve the existing safe DOM pattern: render all provider-originated strings with `textContent` and constructed elements only. Add malicious-markup fixtures that assert literal text and absence of executable DOM nodes.

## Verification

- `node --test tests/web_*.mjs`: **29/29 passed**, exit 0 (existing module-level web suite).
- `git status --short --branch`: isolated worktree clean at inspection; HEAD exactly `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.
- No live provider request, source edit, push, tag, deploy, or destructive cleanup.
- Limitation: existing tests cover provider/module behavior but do not exercise the browser consent state, hidden key field, UI status/live-region behavior, or DOM rendering with hostile provider strings. The five tests above are manual/mock-backed acceptance reproductions to add to lane 08's UI test harness.

## Follow-up prompts preserved

- `docs/release-review/followups/07-consent-gate-a1.md` — state-machine / consent-only verification.
- `docs/release-review/followups/07-egress-key-a2.md` — payload and credential lifecycle verification.
- `docs/release-review/followups/07-dom-error-a3.md` — safe rendering and failure UX verification.

These are distinct, read-only, executable follow-up prompts. They were not dispatched: the exposed projmgrauth OCP tool set provides task reads and prompt-catalog reads, but no prompt publication, task creation, or task-dispatch mutation. The native `chatgpt-ops ps` observation showed 528 ready, 41 working, and 151 retry items; no fleet-capacity decision was inferred from those aggregate counts. No shell/legacy queue/browser-click fallback was used.
