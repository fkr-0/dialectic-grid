# DG07 Export State Seam C3 — host-only verification

- OCP: `DIALECTIC-GRID-DG07-EXPORT-FAILURE-STATE-20261121-C3-20261121-05FA7E`
- Parent: `DIALECTIC-GRID-EXPORT-FAILURE-20261121-647CE2`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Isolation: detached `/home/user/.ws-bridge/worktrees/dg07-export-state-c3-05fa7e`; original `main` not modified.
- Source SHA256: `web/app.mjs` = `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`; `web/analysis.mjs` = `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`.
- Harness SHA256: `tests/07-fu-export-state-c3.mjs` = `a50955646bd66b90ea8c3d73ac6549431bff16baa472ec0021ac9ac9d655ad2d`.

## Boundary and source-grounded state model

The app owns a page-lifetime `analysisReport` variable (`web/app.mjs:28`). `renderAnalysis` enables both report-export buttons based **solely on the truthiness of that sink** (`web/app.mjs:359-369`). There is no revision/provenance comparison. `invalidateAnalysis` resets the sink to null (`web/app.mjs:434-437`). Both export handlers return on null but otherwise convert and call `download` without try/catch (`web/app.mjs:459-469`). The helper constructs a Blob, object URL, anchor/click, then schedules revoke (`web/app.mjs:314-325`). An already emitted downloadable external artifact is independent of later in-memory sink clearing; this harness models captured bytes and does not claim filesystem delivery.

`runAnalysis` disables the *run* button while awaiting and unconditionally assigns completion to the sink; failure sets only status; `finally` re-enables the run button (`web/app.mjs:439-457`). During pending provider analysis, an earlier report remains available. `analyzeGrid` awaits `provider.analyze` before returning (`web/analysis.mjs:520-524`).

Local `saveCell` invalidates only if `editCell` returned changed (`web/app.mjs:628-657`); changed resize invalidates but no-op returns early (`web/app.mjs:686-709`); accepted import replaces workspace and invalidates, while rejected import only records an error (`web/app.mjs:711-729`). Local-only reanalysis writes a fresh report.

## Deterministic harness cases

Invocation: `node tests/07-fu-export-state-c3.mjs`. **14/14 PASS**, exit 0, no browser, DOM, server, hardware, npm or network. The harness extracts and executes the source handler definitions under deterministic VM stubs for UI, storage, workspace, downloads and pending provider; this is a *handler seam test*, not a full DOM or browser integration test.

| Case | Stimulus | Verified outcome |
|---|---|---|
| 01 | Local analysis | Both report export buttons enabled |
| 02 | JSON export | Captured external JSON bytes show revision 1 |
| 03 | No-op `saveCell` | Sink and export enablement retained |
| 04 | Changed `saveCell` | Sink null, exports disabled; prior external JSON untouched |
| 05 | No-op resize | Sink retained |
| 06 | Changed resize | Sink null, exports disabled |
| 07 | Rejected import | Existing sink retained |
| 08 | Accepted import | Sink cleared |
| 09 | Local-only rerun | New report and exports enabled for current revision |
| 10 | Download throwing | Exception escapes; previous sink and button enablement remain |
| 11 | Pending remote analysis | Prior sink remains exportable while run awaits |
| 12 | Changed cell while pending | Sink cleared by edit |
| 13 | Old pending provider resolves | Older revision repopulates sink; both exports reenabled |
| 14 | Markdown export after stale completion | Stale revision exported; earlier captured JSON unchanged |

## Findings and limitation

1. **Confirmed stale in-memory report resurrection.** No run generation token or grid identity guard exists at `web/app.mjs:444-445`. After a successful edit invalidates a report, a pending provider completion can set an earlier-grid report and reactivate both buttons. The revision comparison in cases 12–14 demonstrates the mismatch; no assumption about storage recovery is involved.
2. **Confirmed failed export is unhandled in the handler.** A synchronous conversion/download failure escapes `exportAnalysisJson` or `exportAnalysisMarkdown` without a failure status or sink invalidation. The UI does not attest a successful external save merely because `download` returned: anchor click is only a request to the host.
3. **No-op/rejection preservation is intentional code-path behavior**, not proof that the report is semantically current under concurrent writers. This test models local-only edits; collaborator update paths are outside this C3 ownership.
4. **Captured bytes vs sink:** The earlier JSON export remains an independent representation of revision 1 after sink invalidation; a subsequent stale Markdown export is a newly emitted artifact, not retroactive mutation of the JSON.
5. The harness uses deterministic lightweight workspace/provider stubs and source-extracted handlers. Full DOM events, object URL lifecycle, and provider transport faults need independent validation; no full browser acceptance is claimed.

## Independent follow-up ownership

- `prompts/dg07-export-state-c3-provider-reject.md`: pending provider rejection/status race.
- `prompts/dg07-export-state-c3-export-throw.md`: JSON/Markdown conversion and download exceptions.
- `prompts/dg07-export-state-c3-import-revision.md`: same-revision distinct-grid identity/import seam.

All three prompts preserve the supplied recursive-delegation contract and forbid hardware, browser, deployment and edits to the shared source. Dispatch state must be evidenced separately from the prompt-file creation.
