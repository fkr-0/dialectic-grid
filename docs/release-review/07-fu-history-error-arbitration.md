# DG07 history: stale sink and error arbitration (B1)

- OCP: `DIALECTIC-GRID-DG07-HISTORY-STALE-SINK-ERROR-ARBITRATION-202611-20261121-E5ACBE`
- Parent: `DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-STALE-PROMPT-20261121-7880B2`
- Scope: HOST ONLY, baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`, candidate `7f07e44`. No implementation changes, browser, network or device.
- Reproduce: `node docs/release-review/07-fu-history-error-arbitration.evidence.mjs`.
- Evidence method: execute the exact extracted `runAnalysis` and export function bodies from `web/app.mjs` inside Node `vm`; controlled deferred `analyzeGrid`, stubbed UI render/download and serialization; no DOM/browser or provider/network activity. Mode-bearing fake reports preserve status distinction. **These are UI orchestration tests, not integration tests of actual analysis report serialization.**

## Observed (8 deterministic cases)

Dimensions: first/second mode `local → hybrid-api` versus `hybrid-api → local`; first completion `reject → resolve` versus `resolve → reject`; preexisting sink absent versus `PREVIOUS`. Every combination passed assertions.

| Direction | Completion order | Prior sink | State after first completion | State after second, before exports | JSON / Markdown bytes after exports |
|---|---|---|---|---|---|
| local → API | reject → resolve | none | error, sink null, exports off | good, sink SECOND-hybrid-api, exports on | `{"report":"SECOND-hybrid-api"}` / `# report: SECOND-hybrid-api` |
| local → API | reject → resolve | PREVIOUS | error, sink PREVIOUS, exports on | good, sink SECOND-hybrid-api, exports on | same SECOND-hybrid-api |
| local → API | resolve → reject | none | good, sink FIRST-local, exports on | **error**, sink FIRST-local, exports on | `{"report":"FIRST-local"}` / `# report: FIRST-local` |
| local → API | resolve → reject | PREVIOUS | good, sink FIRST-local, exports on | **error**, sink FIRST-local, exports on | same FIRST-local |
| API → local | reject → resolve | none | error, sink null, exports off | good, sink SECOND-local, exports on | `{"report":"SECOND-local"}` / `# report: SECOND-local` |
| API → local | reject → resolve | PREVIOUS | error, sink PREVIOUS, exports on | good, sink SECOND-local, exports on | same SECOND-local |
| API → local | resolve → reject | none | good, sink FIRST-hybrid-api, exports on | **error**, sink FIRST-hybrid-api, exports on | `{"report":"FIRST-hybrid-api"}` / `# report: FIRST-hybrid-api` |
| API → local | resolve → reject | PREVIOUS | good, sink FIRST-hybrid-api, exports on | **error**, sink FIRST-hybrid-api, exports on | same FIRST-hybrid-api |

All eight cases: `runDisabled=false` immediately after the first completion, **while the second promise remains pending**. Export buttons follow `Boolean(analysisReport)`, independent of status error/good. After either export the status becomes `good` with its export-success message, hiding the immediately prior analysis error.

## Source attribution / causality

- `web/app.mjs:439-456`: `runAnalysis` disables Run on entry; awaits and assigns the *shared* `analysisReport` only on fulfillment; success renders and writes `good`; catch merely writes `error` (does not clear the sink); finally unconditionally enables Run. Thus completing a concurrent invocation unlocks Run while another remains pending.
- `web/app.mjs:359-370`: `renderAnalysis` enables both export controls iff `analysisReport` is truthy; it is called on success, not failure. Failure retains previously rendered button state.
- `web/app.mjs:459-468`: both exports use the current in-memory `analysisReport`, return only on null, and overwrite status with `good`; no run provenance/identity guard.
- `web/app.mjs:327-334`: provider mode is selected per invocation. This harness supplies deterministic mode metadata; it does not exercise HTTP.
- `web/app.mjs:434-437`: explicit invalidation is a separate path and is not invoked in this study.
- `git show 7f07e44:web/app.mjs` confirms the same `runAnalysis`/export branch logic as baseline (observed source excerpt). Any broader candidate equivalence requires independent full-diff verification.

## Verdict

**Falsified status ↔ sink coherence.** The visible terminal analysis status describes whichever promise last completed, not necessarily the provenance or validity of the retained sink. A failing last completion leaves earlier success exportable under error status, while a later successful completion masks the earlier error. Run-button disabled state does not represent outstanding concurrent work. No rejected promise writes a new report; its last-success retention is real and deliberate in the code, but no status annotation explains which run produced exported bytes.

**Boundaries:** mock report serializer bytes are exact for the test seam; real JSON/Markdown exporter serialization, actual browser download click, provider errors, mutation/invalidation, and workspace revision are outside scope and not claimed tested. No implementation fix proposed or applied here.

## Follow-up operator outcomes (native `chatgpt-ops run`)

Three executable prompt files are preserved adjacent to this report. Operator dispatch was attempted for all three, with explicit outcomes:

1. `dg07-error-arbitration-verify-preexport-20261121-a.md`: **sent**; ref `52de7`, state `running`.
2. `dg07-error-arbitration-early-finally-20261121-b.md`: **not sent**; native ABC RPC: `no free live slot in fleet chatgpt`; canonical task suffix `5B787A`.
3. `dg07-error-arbitration-export-order-20261121-c.md`: **not sent**; same native capacity error; canonical task suffix `3BF69F`.

Do not duplicate or bypass these tasks: inspect exact native task state and wait for free physical capacity; only then retry through the native operator. The first task is not yet reviewed or complete merely because its dispatch succeeded.

## Checks / integrity

- `node docs/release-review/07-fu-history-error-arbitration.evidence.mjs`: 8 assertions/cases passed.
- `web/app.mjs` SHA256: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`.
- Evidence script SHA256: `dd6eb801dbe34a7bc14831fc64f96584329abc4fdd7768f0721fe61c7a57b48c`.
