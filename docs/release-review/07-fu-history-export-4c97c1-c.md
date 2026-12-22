# DG07 — Analysis export failure and prior artifact boundary

- Parent: DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-INVALIDATE-PROMPT-20261121-4C97C1
- OCP: DIALECTIC-GRID-EXPORT-FAILURE-20261121-647CE2
- Scope: HOST ONLY; isolated worktree from `25b4265de3afcd0847f22a4fe389b73e6662857a`; candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`. Source unmodified. No browser/device/network/CI/deploy.
- `web/app.mjs` SHA256 on both refs: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`.
- Baseline `web/analysis.mjs` SHA256: `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`.
- Candidate modifies `web/analysis.mjs` provider error behavior, not `web/app.mjs` export functions (`git diff 25b4265 7f07e44 -- web/app.mjs web/analysis.mjs`).

## Observed source and verified behavior

1. Both `exportAnalysisJson()` and `exportAnalysisMarkdown()` are guarded solely by `if (!analysisReport) return` (`web/app.mjs:459-469`). No current workspace revision or title check is performed.
2. `renderAnalysis()` disables both buttons iff report is falsy (`web/app.mjs:359-369`); `invalidateAnalysis()` sets it to null (`434-437`). Thus the in-memory analysis sink is cleared on explicit invalidation, not an external file previously downloaded.
3. Successful local `saveCell` invalidates; no-op edit does not (`628-656`). Successful resize invalidates, no-op resize does not (`686-705`). Successful import invalidates; rejected import leaves previous sink (`711-729`). New grid invalidates (`599-624`). These are source-observed branch facts; DOM event sequences were not replayed in a browser.
4. Local-only `runAnalysis` replaces `analysisReport` with `await analyzeGrid(snapshot,...)`, rerenders buttons, and reports success (`439-457`); candidate provider failures fall back to a local report (`git diff 25b4265 7f07e44 -- web/analysis.mjs` around line 523). Its asynchronous race with invalidation is an independent pending investigation.
5. `analysisReportToJson()` validates schema then JSON-stringifies; cycles and getters can cause conversion exceptions (`web/analysis.mjs:643-646`). Markdown validates schema then dereferences nested members without completeness validation (`648-725`).
6. Neither analysis export catches conversion or `download()` exceptions; success status is only set after download returns (`web/app.mjs:459-469`). Contrast ordinary grid exports with `try/catch` (`659-683`). `download()` creates object URL, appends/clicks/removes link and schedules revocation; failure before cleanup can leak a node/object URL (`314-325`). This leak is an inference, not browser-observed.
7. A previously downloaded file's bytes are external to `analysisReport`; clearing the in-memory sink cannot revoke those bytes. They can be stale relative to a newly edited workspace even while analysis exports are now disabled. This is a state/ownership inference. The export function neither reads nor deletes older artifacts.

## Deterministic host-only checks

Run with Node 26 module imports of `web/core.mjs` and `web/analysis.mjs`, a fixed-date 1×1 GridWorkspace, plus source assertions on `web/app.mjs`. All eleven assertions passed, exit 0:

| Case | Expected | Observed |
|---|---|---|
| JSON valid report | title serialized | PASS |
| Markdown valid report | heading includes title | PASS |
| JSON invalid schema | throws unsupported report | PASS |
| Markdown invalid schema | throws unsupported report | PASS |
| JSON null report | throws unsupported report | PASS |
| Markdown null report | throws unsupported report | PASS |
| JSON cyclic report | throws circular error | PASS |
| Markdown null grid | throws TypeError | PASS |
| JSON UI null guard | guard present | PASS |
| Markdown UI null guard | guard present | PASS |
| UI invalidation | null assignment present | PASS |

A preliminary VM UI harness passed five checks then failed because its harness global binding was incorrectly reset; a second attempt repeated the harness issue. Neither failure is evidence of an application defect. The eleven passing tests above are the reproducible evidence; they do not demonstrate actual download/browser behavior. No npm, browser or network was used.

## Assessment

The pre-export null guard protects invalidated in-memory reports, but does not validate provenance freshness or prevent failures within serialization/download. A failed conversion/download leaves `analysisReport` non-null and thus buttons enabled; an exception escapes its click listener without the ordinary grid-export error message. A preexisting downloaded artifact remains independent, potentially stale. Confidence high for source branches/real serializer tests; moderate for browser-specific failure effects pending independent stubs.

## Independent follow-up ownership

- C1 `DG07-EXPORT-CONVERSION-FAULT-C1`: hostile serializers, nested aliases, getters.
- C2 `DG07-EXPORT-DOWNLOAD-LIFECYCLE-C2`: Blob/URL/link failure injection and cleanup.
- C3 `DG07-EXPORT-STATE-SEAM-C3`: end-to-end host DOM stubs for state and stale artifact boundaries.

These are follow-up investigations, not proof of correction; no source implementation was changed.
