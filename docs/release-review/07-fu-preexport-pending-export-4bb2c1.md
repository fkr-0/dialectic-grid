# DG07 pre-export pending-second-analysis evidence

- OCP: `DIALECTIC-GRID-07-FU-PREEXPORT-PENDING-EXPORT-4BB2C1-PROMPT-20261121-0DB2A5`.
- Scope: host-only, isolated detached worktree at baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`; candidate `7f07e44` not executed by this harness.
- Parent artifact `07-fu-history-error-preexport-verification.md` was absent from initial checkout and fresh pinned baseline; neighboring `07-fu-history-export-interleave.md` was read.
- Evidence script `07-fu-preexport-pending-export-4bb2c1-evidence.mjs`, SHA256 `80bed8b8f994ee3568e8ece1574dbf4b1422011e736b1c7c441253e46e1ec99b`.
- Evidence JSON `07-fu-preexport-pending-export-4bb2c1-evidence.json`, SHA256 `a86578b241aebd24d64cc4443e6fcf0d6ff3f595c0a8f077f93335eadfb3c3ea`.
- Source hashes: `web/app.mjs` `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`; `web/analysis.mjs` `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`.
- Reproduce: `node docs/release-review/07-fu-preexport-pending-export-4bb2c1-evidence.mjs` (PASS 4 cases, 8 payloads).

## Source attribution and mechanism

- `web/app.mjs:439-457`: `runAnalysis` disables only run button, sets analyzing status, awaits second `analyzeGrid`, then replaces `analysisReport` on fulfillment. On rejection, status becomes failure but previous report is left untouched. Finally re-enables run button.
- `web/app.mjs:459-469`: export handlers guard only absence of report, serialize existing `analysisReport`, call download, then announce successful export.
- `web/app.mjs:359-364`: export controls disabled only when `!analysisReport`; pending second analysis does not invoke `renderAnalysis` or clear report.
- `web/analysis.mjs:477-528`: authentic local and hybrid results from `analyzeGrid`, including provider-sanitation path.
- `web/analysis.mjs:643-648`: real JSON and Markdown formatters.

## Observed deterministic timelines

First analysis completes before second begins. Second's `analyzeGrid` result is deferred through a controlled promise. Export handlers are invoked while deferred promise remains unsettled, then that promise resolves or rejects. Every case checks report object identity, run-button state, status order, and exact bytes of both outputs against actual serializations.

| Case | Pending report | Pending JSON / Markdown bytes | Status chronology after starting second | Final report |
|---|---|---|---|---|
| local → resolve | FIRST | 4341 / 1602 | Analyzing → JSON exported → Markdown exported → local completed | SECOND |
| local → reject | FIRST | 4341 / 1602 | Analyzing → JSON exported → Markdown exported → Analysis failed | FIRST |
| hybrid → resolve | FIRST | 4523 / 1654 | Analyzing → JSON exported → Markdown exported → local completed | SECOND |
| hybrid → reject | FIRST | 4523 / 1654 | Analyzing → JSON exported → Markdown exported → Analysis failed | FIRST |

Each pending report remains reference-identical to FIRST and each payload matches `analysisReportToJson/Markdown(FIRST)` byte-for-byte. Before settlement the run button is disabled; after settlement it is enabled. The final report is SECOND on resolution and FIRST on rejection. The export success status visibly overwrites the pending analysis status, until final outcome overwrites that status again.

## Observed vs inferred

**Observed:** extracted original handler source executed under Node VM; original analysis engine and both serializing functions; four deterministic deferred-promise cases; eight captured UTF-8 strings with lengths and per-payload SHA256 in evidence JSON. Hybrid FIRST was generated via authentic provider `analyze`, not manual mutation.

**Inferred from source:** the DOM export buttons remain enabled while second analysis is pending, because the render function toggles their disabled state only based on the retained report and no pending render occurs. Actual native browser event dispatch, Blob URL download and user-click accessibility are untested. Second deferred outcome used an injected promise at the handler boundary; this tests handler state arbitration, not endpoint timing. Candidate revision behavior requires independent re-execution.

## Follow-up ownership

1. Independent candidate parity and real DOM disabled-state assertion: prove or falsify across both SHAs without touching source.
2. Second hybrid provider deferred and failure semantics: control the genuine provider promise instead of injecting the entire handler-level analyze result.
3. Export failure/status arbitration during pending second run: force synchronous conversion exceptions, verify old-report identity and exact status consequences.

Do not duplicate nearby OCP history/export tasks. No source edits, browser, GPU, network, npm, devices, push or deployment performed.
