# DG07 — Markdown/JSON empty-array field visibility audit

**Task:** `DIALECTIC-GRID-EMPTY-ARRAY-20261120-957DFA`  
**Catalog prompt:** `dialectic-grid-empty-array-20261120-957dfa`  
**Dispatch attempt:** `87ef6af71ea041bf903c5bfa8d3df7e4`  
**Parent:** `DIALECTIC-GRID-DG07-REPORT-SINK-FU-JSON-MARKDOWN-PARITY-2026112-20261120-AE2EE8`  
**Scope:** host-only; source-read-only; isolated worktree; no implementation edits.

## Result

The five `semanticProvider` arrays are structurally retained by the JSON sink, including empty arrays. The Markdown sink deliberately suppresses an individual array heading and list when the value is an empty array. This is a presentation policy, not evidence that a nonempty provider finding was dropped. However, Markdown is not shape-preserving for this part of the object: in an all-empty report, readers see the parent provider section and summary but cannot distinguish the five present empty fields from omitted fields by reading the Markdown alone.

**PASS — 9 deterministic fixtures**

- JSON array-key presence: **45/45 field slots** across nine fixtures, including every `[]`.
- Markdown field-heading visibility: **30/45 (66.67%)** overall.
- Each individually empty field: **4/5 headings visible**; the other four populated fields remain rendered.
- All five empty: **0/5 field headings**, while `## Optional semantic provider` and the provider summary remain visible.
- Baseline/implementation equality: **9/9 semanticProvider JSON values equal** and **9/9 Markdown outputs byte-identical**.

## Pinned inputs and source identity

| Item | Exact identity |
|---|---|
| Baseline | `25b4265de3afcd0847f22a4fe389b73e6662857a` |
| Implementation | `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` |
| Worktree base | `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` |
| Worktree | `/home/user/.ws-bridge/worktrees/dialectic-grid-46c031cb` |
| Shared source checkout | `/home/user/code/dialectic-grid` (dirty before this task; not modified) |

Source file identity and SHA256:

| File | Baseline blob | Implementation blob | SHA256 (baseline / implementation) |
|---|---|---|---|
| `web/analysis.mjs` | `3228405b25d9bbe0636f3b2f2f5efc4de7170527` | `2b30ee922a0a4b62cb875a451e81171bde2c0075` | baseline `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`; implementation `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |
| `web/app.mjs` | `7cb804db7439a60067ee03c93dc6b0e3429512b3` | same | `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4` |
| `tests/web_core.mjs` | `7149e3cb8d34989543dfe9e9417b7e27c2ed2ecb` | same | `ddf0445aea77198322ad63a0d81aeb46502682a9a6388e2ea9321abdc4bf8e42` |

The diff between the pinned revisions is confined, within the inspected report path, to provider input validation/fallback and adjacent transport hardening in `web/analysis.mjs`. The JSON and Markdown exporter functions are unchanged. `web/app.mjs` and `tests/web_core.mjs` are byte-identical between the pins.

## Exact code references

### Provider input and normalized report

- Baseline `web/analysis.mjs:449-475`: `sanitizeProviderArray` converted non-array inputs to `[]`; `sanitizeProviderResult` filled each of the five fields from the input, defaulting missing arrays through that coercion.
- Implementation `web/analysis.mjs:450-480`: arrays are required; valid `[]` passes naturally through `slice(...).map(...)`; object-level validation constrains allowed keys and requires the five array keys to be own properties.
- Implementation `web/analysis.mjs:525-534`: provider errors are caught, the semantic provider payload is set to null, an error status is recorded and the engine falls back to local mode. The valid-empty fixtures did not trigger this fallback.

### JSON sink

- Both commits: `web/analysis.mjs:657-660`.
- The JSON serializer directly applies `JSON.stringify(report, null, 2)`. Because each empty array remains present in the normalized `semanticProvider` object, each is emitted as a key with value `[]`.

### Markdown sink

- Both commits: `web/analysis.mjs:662-744`.
- Parent section gate: line 729, `if (report.semanticProvider)`.
- Parent title and summary: lines 730-731.
- Field iteration and empty-array filter: lines 732-734. In particular, line 733 skips values when `!value.length`; only nonempty arrays gain a `### field` heading and list.
- Nonempty items are emitted as strings or `JSON.stringify(item)` at lines 735-738.

### DOM display (static source inspection only)

- Both commits: `web/app.mjs:416-430`.
- Parent panel and summary render when `analysisReport.semanticProvider` is truthy (lines 416-421).
- Per-array subheadings are skipped for empty arrays (line 423); nonempty values produce a heading and list (lines 424-429).
- The implementation and baseline `web/app.mjs` blobs are identical. This audit did not execute a browser or a DOM harness; DOM observations are static control-flow findings, not runtime UI evidence.

## Deterministic fixture method

Runner: `docs/release-review/evidence/dg07-md-empty-array/run-fixtures.mjs`

The runner reads each pinned `web/analysis.mjs` via `git show`, imports it as an in-memory `data:` module, and calls the real exported `analyzeGrid`, `analysisReportToJson`, and `analysisReportToMarkdown` functions using a deterministic one-cell snapshot and a mocked provider. It does not checkout, modify or execute a network provider, browser, endpoint, or app build.

The five array fields tested:

1. `unsupportedClaims`
2. `fallacies`
3. `counterarguments`
4. `evidenceAssessment`
5. `strengtheningSuggestions`

Each one-field fixture sets exactly one field to `[]` and supplies a nonempty object in each of the other four fields. Additional fixtures test all five empty, alternating empty/nonempty arrays, a two-empty/three-object combination, and all five fields populated with objects. Assertions check JSON key presence and array lengths, Markdown heading presence/absence, object JSON rendering, plus byte-for-byte parity between revisions.

### Per-fixture results

| Fixture | Empty arrays | JSON fields present | Markdown headings visible | Parent + summary visible |
|---|---:|---:|---:|---|
| single-empty-unsupportedClaims | 1 | 5/5 | 4/5 | yes |
| single-empty-fallacies | 1 | 5/5 | 4/5 | yes |
| single-empty-counterarguments | 1 | 5/5 | 4/5 | yes |
| single-empty-evidenceAssessment | 1 | 5/5 | 4/5 | yes |
| single-empty-strengtheningSuggestions | 1 | 5/5 | 4/5 | yes |
| all-five-empty | 5 | 5/5 | 0/5 | yes |
| alternating-empty | 3 | 5/5 | 2/5 | yes |
| two-empty-two-object-rest | 2 | 5/5 | 3/5 | yes |
| all-five-nonempty-objects | 0 | 5/5 | 5/5 | yes |
| **Total / aggregate** | **15** | **45/45 field slots** | **30/45 = 66.67%** | **9/9** |

The aggregate denominator is nine fixtures × five potential array headings. The aggregate 66.67% is intentionally not a data-loss rate: it counts absent headings for empty arrays as hidden presentation headings. The JSON sink retains the empty-array properties in all cases. The Markdown sink does not explicitly encode those empty properties.

## Interpretation and limitations

1. **No empty-array sanitizer regression found.** Both revisions accept the valid empty arrays in all nine fixtures. The stricter implementation schema validation changes malformed/missing-field behavior, not the acceptance of a present array with length zero.
2. **Markdown omission is intentional filtering.** The `!value.length` guard makes output compact by omitting empty subsections. It does not drop nonempty object items in these fixtures.
3. **Markdown is not a lossless structural export.** The empty keys/values are not represented explicitly, so the Markdown text by itself does not preserve the complete five-field schema. JSON is the structured/shape-preserving export.
4. **Visibility figures are source/output-level, not a UI usability score.** The Markdown output was executed. Browser DOM behavior was inspected statically only.
5. **Bounded verification.** No npm test suite, browser, GPU, endpoint, device, CI, release, deployment or network Git was used. The tests cover the five empty arrays and representative object mixtures, not every sanitizer type/limit edge. The three follow-up prompts isolate those remaining seams.

## Follow-up campaign and dispatch blocker

Canonical OCP inspection was performed through the original `dialectic-grid` workspace identity. The current task was observed as `running`; its parent parity task was `terminal` with `blocked_retriable` because the parent tab completed without a worker checkpoint. The existing task inventory was searched before follow-up design. Existing report-sink children include:

- `DIALECTIC-GRID-DG07-REPORT-SINK-FU-HISTORY-IDENTITY-20261120-C-20261120-51A822` — terminal
- `DIALECTIC-GRID-DG07-DUAL-FU-REPORT-SINK-20261120-C-20261120-008D9A` — terminal
- `DIALECTIC-GRID-DG07-REPORT-SINK-FU-JSON-MARKDOWN-PARITY-2026112-20261120-AE2EE8` — terminal (parent)
- `DIALECTIC-GRID-DG07-REPORT-SINK-FU-LOCAL-REPLACEMENT-20261120-B-20261120-53CCC3` — terminal

No existing task with the three new unique follow-up identities was found.

Three distinct, executable prompt files are preserved under `docs/release-review/evidence/dg07-md-empty-array/followups/`:

| Identity | Independent scope |
|---|---|
| `DG07-MD-EMPTY-PROVIDER-SHAPE-EDGE-20261121-A` | Omitted/null/non-array versus valid-empty required provider arrays, sanitizer/fallback semantics |
| `DG07-MD-EMPTY-DOM-RENDER-VISIBILITY-20261121-B` | Headless fake-DOM render seam and heading/list visibility |
| `DG07-MD-EMPTY-OBJECT-SERIALIZATION-20261121-C` | Nonempty object/primitive normalization and Markdown serialization fidelity |

**Actual child dispatches: 0/3.** The connected projmgrauth tools available in this session exposed read-only `ocp_prompt_catalog`, `ocp_tasks` and `ocp_task_sets`, plus task creation/transition APIs, but no canonical `ocp_task_dispatch` and no catalog prompt create/publish API. The fleet playbook requires the dedicated OCP dispatch and prompt catalog lifecycle and explicitly forbids shell/browser/legacy-queue substitutes. Therefore dispatch fails closed; no OCP tasks were created or queued. The three prompt files are preserved as the required fallback deliverables. This is a tool-capability blocker, not a fleet-capacity rejection, and no claim is made that any follow-up was sent.

## Evidence inventory

- `docs/release-review/evidence/dg07-md-empty-array/run-fixtures.mjs`
- `docs/release-review/evidence/dg07-md-empty-array/fixture-results.json`
- `docs/release-review/evidence/dg07-md-empty-array/SHA256SUMS.txt`
- `docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-PROVIDER-SHAPE-EDGE-20261121-A.md`
- `docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-DOM-RENDER-VISIBILITY-20261121-B.md`
- `docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-OBJECT-SERIALIZATION-20261121-C.md`

No source files were modified; no commit or push was made.
