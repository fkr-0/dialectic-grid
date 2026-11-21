# DG07 pending-await input isolation

OCP: DIALECTIC-GRID-07-HISTORY-MUTATION-PENDING-INPUT-ISOLATION-20261121-5728C8

## Method

Fresh managed worktree pinned to baseline 25b4265de3afcd0847f22a4fe389b73e6662857a. Read-only git-show loads web/analysis.mjs at baseline 25b4265 and candidate 7f07e44, imported from in-memory data URL. Deferred provider promises explicitly pause after receiving {snapshot,localReport}; mutation happens before resolving. Fixed generatedAt; no network, npm, browser, source edits.

Fixture: docs/release-review/evidence/07-history-pending-input-isolation.mjs. Execute: node docs/release-review/evidence/07-history-pending-input-isolation.mjs. Each JSON output line includes eight deterministic cases and SHA-256 for JSON and Markdown exports.

Source SHA-256: baseline `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`; candidate `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`.

## Results

| Pending provider mutation | Baseline local report | Candidate local report | JSON / Markdown effect |
|---|---|---|---|
| snapshot.title | unchanged | unchanged | none from snapshot edit |
| snapshot.revision | unchanged | unchanged | none from snapshot edit |
| snapshot.cells[0].thesis | unchanged | unchanged | none from snapshot edit |
| snapshot.cells[0].synthesis | unchanged | unchanged | none from snapshot edit |
| localReport.summary | changed | changed | both hashes change |
| localReport.totals.averageStrength | changed | changed | both hashes change |
| localReport.cells[0].strength.score | changed | changed | both hashes change |
| localReport.cells[0].thesis | changed | changed | JSON hash changes, Markdown unchanged |

Baseline unmutated JSON/MD SHA: `ce6e2ae06664fdd10f8e3e885775f52f193b453f482bd759e6db55ad71a4d54f` / `c1bd012b14c4d339ff29f89518c14b0aa7f8a13818c0949a85b38fefd025d79e`.
Candidate unmutated JSON/MD SHA: `9eb9fd3be1a85969262af7cd054e9885a2e67f9bfe7da5b1b873c061016247ad` / `8f02c3a5083fe8e9e0f1112da82997827ded27122e8aaaac1455ef1791f85342`.

Candidate caveat: every case returned providerError = `Remote analysis unavailable; local results preserved (invalid response or connection failure).` and semanticProvider = null. Cause: candidate provider validation/fallback differences; the observed localReport mutations survive this fallback. The fixture provider returns a minimal summary-only object, so this does **not** prove that a fully conformant provider response would fallback; needs independent verification.

## Interpretation

The local grid report is computed synchronously before the provider await. The provider receives the caller's original snapshot object but mutation of it after computation does not rewrite report.grid or report.cells. By contrast, the provider directly receives the same mutable localReport object that is subsequently serialized, so it can modify advisory output even without returning such changes. Thus stable grid attribution does not imply stable local analysis content. Candidate fallback is no integrity boundary for localReport.

## Follow-up operator queue

Three uniquely identified standalone executable prompts stored under docs/release-review/followups/: snapshot-provider-prompt.md, fallback-provenance.md, export-field-coverage.md. Their dispatch must use canonical ChatGPT ABC OCP after duplicate/capacity checks. No child dispatch is claimed until a verified dispatch receipt exists.
