# DG07 report history and identity — host-only verification

- OCP: DIALECTIC-GRID-DG07-REPORT-SINK-FU-HISTORY-IDENTITY-20261120-C-20261120-51A822
- Parent: DIALECTIC-GRID-DG07-DUAL-FU-REPORT-SINK-20261120-C-20261120-008D9A
- Baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a
- Candidate: 7f07e44
- Scope: no implementation edits, offline host-only; worktree dialectic-grid-8abcceec.
- Reproduce: `node docs/release-review/07-fu-report-history-identity.evidence.mjs`.
- Result: **16/16 passes, zero failures**, 8 cases per revision; counters: `http200=6` (2 successful provider fixtures plus 4 explicitly simulated pending HTTP-200 completions), `providerCalls=2`, `retained=5`, `exports=14`. The concurrent mocked providers do not instantiate fetch or HTTP transport; their successful callbacks model HTTP-200 outcomes rather than proving HTTP integration.

## Deterministic cases

| # | Assertion | Baseline | Candidate |
|---|---|---|---|
| 1 | Hybrid report and semantic summary | pass | pass |
| 2 | Original hybrid JSON and Markdown exports | pass | pass |
| 3 | Explicit local follow-up creates independent report and replaces simulated sink | pass | pass |
| 4 | Retained earlier hybrid object still exports same semantic text | pass | pass |
| 5 | Current local report JSON has null semanticProvider, Markdown omits optional section | pass | pass |
| 6 | Provider rejection vs sink identity | rejection preserves former sink | new local report with providerError replaces sink |
| 7 | Two concurrent successful provider callbacks, B finishes before A | last assignment A wins; B remains intact | same |
| 8 | Earlier captured successful report still exports after concurrent completions | pass | pass |

## Observed from executed code

- `analyzeGrid` builds a fresh `report` object for each invocation (web/analysis.mjs ~477-526). No report store or history is present in this function.
- `analysisReportToJson/Markdown` consume the passed report directly, so a retained reference exports independently of later reports. JSON and Markdown assertions passed.
- Candidate 7f07e44 catches remote exceptions inside `analyzeGrid`, annotates `providerError`, clears semanticProvider and sets mode `local`. Baseline propagates the exception.
- Each of two pending provider promises resolves to its own report; completion order alone does not mutate the other report.

## Inferred UI consequences (not browser-observed)

- `web/app.mjs` maintains a single `analysisReport` variable. `runAnalysis` assigns only when `await analyzeGrid` resolves and re-renders; its catch keeps the prior value. Thus baseline remote failure retains previous export buttons/content, whereas candidate remote failure replaces it with local-only report and drops the old hybrid semantic export *unless an external caller retained a reference*.
- Both export handlers use only the current `analysisReport` and immediately serialize it. There is no history UI or prior-report selector. A previously generated downloadable file remains independent of future in-memory sink changes.
- Two overlapping UI invocations can assign in completion order; a delayed older invocation may overwrite newer analysis. The run button is disabled while running, so normal clicking prevents simple overlap, but programmatic/in-flight reentrancy is not guarded by a request sequence. This is source inference, not a demonstrated browser race.
- `invalidateAnalysis` unconditionally clears the sink upon grid mutations; previous report objects remain exportable only if retained elsewhere.

## Preservation and boundaries

- No source or main edits, no network, GPU, browser, devices, npm, push, CI or deployment.
- No externally retained reference is created by the present app; the evidence harness explicitly stores one to distinguish object persistence from UI accessibility.
- Exact artifact SHA256 recorded after final verification in OCP checkpoint. Source/candidate loaded from pinned `git show` without checkout or modification.
- Distinct follow-up seams: UI stale-completion ordering, snapshot mutation after generation, and user-triggered invalidation/recovery. Avoid existing report Markdown, accessor, Unicode and HTTP transport tasks.
