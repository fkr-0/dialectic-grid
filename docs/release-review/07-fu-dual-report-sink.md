# DG07 dual-accessor report sink — independent host review

- OCP: `DIALECTIC-GRID-DG07-DUAL-FU-REPORT-SINK-20261120-C-20261120-008D9A`
- Unique identity: `DG07-DUAL-FU-REPORT-SINK-20261120-C`
- Parent: `DIALECTIC-GRID-07-FU-TRANSPORT-DUAL-CAPABILITY-PROMPT-20261120-0694C5`
- Baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`; implementation `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.
- Scope: HTTP 200 only, conflicting dual accessors, `analyzeGrid` report modes, local preservation and JSON/Markdown serialization. No source edit, no browser/endpoint.
- Isolated worktree: `/home/user/.ws-bridge/worktrees/dg07-report-sink-008d9a` (detached implementation).

## Observed contract

1. Baseline `web/analysis.mjs` uses `await response.json()` on HTTP 200 (baseline circa line 624). Implementation uses `response.text()` whenever callable, otherwise `JSON.stringify(await response.json())` (implementation lines 638–642). No comparison or reconciliation of both accessors occurs.
2. Valid contradictory summaries yield the text-side semantic summary, with `fetch=1, text=1, json=0`. This is deterministic transport precedence, **not** independent proof that the text summary is the truthful one.
3. Invalid text with a valid JSON-side result, invalid envelope text, thrown text, and null text each return a local report, `semanticProvider=null`, `providerError` set, `engine.mode=local`. JSON-side content is never consulted in these dual-accessor cases.
4. Both `analysisReportToJson()` and `analysisReportToMarkdown()` serialize the same active `analyzeGrid` result: hybrid reports carry the text-side advisory; local reports have no semantic section in Markdown and a null semanticProvider in JSON. Local cells, totals and grid revision survive provider failure.
5. A prior hybrid report object and its JSON/Markdown exports remain stable after a *separate* failed analysis creates a new local report. Neither serialized *new* report includes the old summary.
6. Existing `web/app.mjs` `runAnalysis()` assigns `analysisReport = await analyzeGrid(...)` (line 444), so a successful fallback result replaces the prior report reference. On an outer thrown exception, that assignment does not execute and the previous reference remains (lines 443–454). The latter is **inferred from source**, not browser-tested, and outside the successful-HTTP report tests.

## Reproduction and counters

Commands through authenticated workspace bridge in isolated checkout:

```sh
git show 25b4265:web/analysis.mjs
git diff 25b4265..7f07e44 -- web/analysis.mjs
node --test docs/release-review/evidence/07-fu-dual-report-sink.test.mjs
node --test tests/web_core.mjs
```

| Case | HTTP | fetch | text | json | Mode | Serialized result |
|---|---:|---:|---:|---:|---|---|
| 01 text=A vs JSON=B | 200 | 1 | 1 | 0 | hybrid-api | A in JSON and Markdown |
| 02 text=B vs JSON=A | 200 | 1 | 1 | 0 | hybrid-api | B in JSON and Markdown |
| 03 invalid text, valid JSON | 200 | 1 | 1 | 0 | local | no advisory |
| 04 invalid envelope, valid JSON | 200 | 1 | 1 | 0 | local | no advisory |
| 05 thrown text, valid JSON | 200 | 1 | 1 | 0 | local | no advisory |
| 06 null text, valid JSON | 200 | 1 | 1 | 0 | local | no advisory |
| 07 valid text, unused JSON | 200 | 1 | 1 | 0 | hybrid-api | text advisory |
| 08 valid nested text, JSON error | 200 | 1 | 1 | 0 | hybrid-api | text advisory |
| 09 old hybrid then invalid new | 200 each | 2 | 2 | 0 | old hybrid / new local | old stable, new clean |

**Results:** 9/9 isolated tests passed; 24/24 existing `tests/web_core.mjs` passed. The eight single-response tests each assert both exporter outputs and exact accessor counters. Case 09 verifies object identity-sensitive historical preservation across two calls.

## Assessment

- **Observed:** HTTP 200 dual-accessor contradictions are resolved by exclusive text precedence, with no disclosure or source-of-truth ambiguity surfaced to the report consumer. Invalid text causes local fallback even if the unused `json()` accessor contains an otherwise valid result.
- **Observed:** The local report is preserved and serializable on provider failure; no stale semantic supplement leaks into its exports.
- **Inference / policy question:** Whether a transport should trust `text()` exclusively or reconcile anomalous injected dual-accessor implementations is a contract decision. Ordinary Fetch Response body consumption does not promise independent, simultaneously usable `text()` and `json()` calls; the conflict is artificial in these injected fakes.
- **Not tested:** Actual DOM state and download click behavior, status error handling, byte-budget/timeout/multipart/Unicode normalization, network endpoints.

## Follow-up scopes

Three distinct dispatch-ready operator prompt files are preserved in `docs/release-review/evidence/prompts/`:
- `dg07-report-sink-fu-json-markdown-parity-20261120-a.md`
- `dg07-report-sink-fu-local-replacement-20261120-b.md`
- `dg07-report-sink-fu-history-identity-20261120-c.md`

Each includes the recursive-delegation and special-campaign contracts verbatim. Delivery status must be verified from `chatgpt-ops` receipts; prompt creation alone is not dispatch.

### Actual operator dispatch evidence

Executed:

```sh
chatgpt-ops run docs/release-review/evidence/prompts/dg07-report-sink-fu-json-markdown-parity-20261120-a.md docs/release-review/evidence/prompts/dg07-report-sink-fu-local-replacement-20261120-b.md docs/release-review/evidence/prompts/dg07-report-sink-fu-history-identity-20261120-c.md --project dialectic-grid --priority 80
```

- A: operator receipt `sent 63dbe ... -> running` (actual dispatch).
- B: operator receipt `sent 5fad9 ... -> running` (actual dispatch).
- C: operator exit code 1: `ABC RPC remote error: fleet chatgpt/0 requires 1 safe target removals to heal window 774437957 but only 0 non-active targets are proven recyclable; refusing destructive mutation` (not delivered). **Do not retry blindly or bypass ABC safety.** C remains a full executable prompt and needs operator-controlled safe capacity/reconciliation before dispatch.
- Pre-dispatch health observation: `chatgpt-ops status` showed memory 86.91% vs 66% admission ceiling, with automatic admission disabled. Exact sends A/B succeeded independently; C failed on a separate hard fleet-window safety guard.
