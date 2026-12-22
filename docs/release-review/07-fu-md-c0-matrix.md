# DG07 follow-up: semantic-provider C0 scalar fidelity matrix

**Task:** `DIALECTIC-GRID-DG07-MD-C0-MATRIX-20261121-8F8278-B`  
**Parent:** `DIALECTIC-GRID-SCALAR-FIDELITY-20261120-8F8278`  
**Pins:** baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`; candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`  
**Execution:** host-only Node v26.13.1; built-in modules only; no installs; two independent clean isolated worktrees; no source edits.

## Result

**266 assertions passed per pin.**

The C0 policy is identical at both pinned revisions for the tested valid provider payload. The 33 scalar cases (U+0000..U+001F plus U+007F) were applied independently as top-level string items and as shallow-object string properties. Each pin passed 266 assertions, including 67 JSON roundtrip checks and 66 Markdown byte-sequence checks. The normalized in-memory records, full pretty JSON output, Markdown output, shared fixture, and byte dump have identical content hashes between pins.

The five characters U+0009..U+000D collapse to a single ASCII space under the existing JavaScript `/\s+/g` normalizer. The other 27 C0 controls plus DEL survive in memory. For JSON output, JSON.stringify escapes all U+0000..U+001F controls; U+0008, TAB, LF, FF and CR use short escapes where applicable, while the remaining controls use lowercase `\u00xx`. DEL U+007F remains a literal byte `7f`.

Markdown serialization is shape-dependent: top-level string items are inserted literally into the Markdown list line; object items use JSON.stringify before insertion. Consequently retained C0 bytes appear literally in top-level list items but as JSON escapes inside object items. DEL is literal in both shapes. This is a byte-level producer finding only; no Markdown parser or renderer was invoked, so no consumer-visible display behavior is claimed.

## Exact behavior matrix

The input fixture for each codepoint is UTF-8 bytes `4c <control-byte> 52` (`L`, control scalar, `R`). For retained scalars, the in-memory UTF-8 bytes remain that exact three-byte sequence; for normalized whitespace scalars the in-memory bytes become `4c 20 52`. The exact output bytes for every codepoint, top-level and object shape, raw JSON, post-sanitization JSON, and Markdown are recorded in the TSV byte dump for both pins.

| Codepoint | JS `\s`? | Input bytes | In-memory bytes | JSON.stringify value form | Markdown top-level item | Markdown object item |
|---|---:|---|---|---|---|---|
| U+0000 | no | `4c 00 52` | `4c 00 52` | `L\u0000R` | literal `00` | JSON escape |
| U+0001..U+0007 | no | `4c 01..07 52` | unchanged | `\u0001..\u0007` | literal C0 byte | JSON escape |
| U+0008 | no | `4c 08 52` | unchanged | `L\bR` | literal `08` | `\b` escape |
| U+0009 TAB | yes | `4c 09 52` | `4c 20 52` | raw source stringify: `L\tR`; sanitized value: `L R` | space after normalization | space after normalization |
| U+000A LF | yes | `4c 0a 52` | `4c 20 52` | raw source stringify: `L\nR`; sanitized value: `L R` | space after normalization | space after normalization |
| U+000B VT | yes | `4c 0b 52` | `4c 20 52` | raw source stringify: `L\u000bR`; sanitized value: `L R` | space after normalization | space after normalization |
| U+000C FF | yes | `4c 0c 52` | `4c 20 52` | raw source stringify: `L\fR`; sanitized value: `L R` | space after normalization | space after normalization |
| U+000D CR | yes | `4c 0d 52` | `4c 20 52` | raw source stringify: `L\rR`; sanitized value: `L R` | space after normalization | space after normalization |
| U+000E..U+001F | no | `4c 0e..1f 52` | unchanged | `\u000e..\u001f` | literal C0 byte | JSON escape |
| U+007F DEL | no | `4c 7f 52` | `4c 7f 52` | literal DEL byte | literal `7f` | literal `7f` |

**Whitespace terminology:** The implementation uses ECMAScript regular-expression `\s`, not the narrower JSON-text whitespace grammar. JSON whitespace is TAB, LF, CR and space; VT (U+000B) and FF (U+000C) are *not* JSON whitespace even though ECMAScript `\s` matches them. Thus all five U+0009..U+000D normalize here, but only TAB/LF/CR are JSON whitespace characters. The test deliberately retains this distinction.

## Baseline / candidate comparison

| Measure | Baseline 25b4265 | Candidate 7f07e44 | Parity |
|---|---:|---:|---|
| Codepoint cases | 33 | 33 | equal |
| Top-level strings | 33 | 33 | equal |
| Shallow-object values | 33 | 33 | equal |
| Assertions passed | 266 | 266 | equal |
| JSON roundtrip checks | 67 | 67 | equal |
| Markdown byte checks | 66 | 66 | equal |
| Markdown bytes | 3,790 | 3,790 | equal |
| Semantic-provider JSON bytes | 8,127 | 8,127 | equal |
| Per-case records | identical | identical | byte-identical |
| Full provider JSON SHA-256 | `25be1867eee4a1d3806611f0f591cf710b708ed915e6f48909349f418e95151a` | same | equal |
| Markdown SHA-256 | `3373ea2fec15306c4281f2c171039b686bc591055f094440cfe1f465294507e0` | same | equal |
| Fixture SHA-256 | `9f27ee1905d994de43bf65a9d27362bd5922b93c5c558caa498a983165b92640` | same | equal |
| Byte-dump TSV SHA-256 | `33a5df448295b3402abac2f5a0050f3910b30d09c8c153ad015cbad2fd195632` | same | equal |

Source files are not byte-identical across revisions, as expected. Their SHA-256 values are:

- Baseline `web/analysis.mjs`: `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`
- Candidate `web/analysis.mjs`: `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`

The candidate adds strict provider object/schema checks (allowed keys, required summary and required arrays); this test supplies the complete valid schema to isolate scalar fidelity. These schema changes do not alter the tested valid payload's C0 normalization or serializer bytes. Schema rejection behavior is deliberately left to a separate follow-up.

## Source references

All references are to `web/analysis.mjs` at the respective pinned commit.

| Behavior | Baseline | Candidate |
|---|---|---|
| `normalizeSpace` uses `String(value ?? "").replace(/\s+/g, " ").trim()` | lines 19–21 | lines 20–22 |
| `excerpt` delegates to `normalizeSpace` | lines 23–26 | lines 24–27 |
| Top-level semantic-provider strings call `excerpt(item, MAX_PROVIDER_TEXT)` | lines 449–463, especially 452 | lines 450–464, especially 453 |
| Shallow-object string properties call `excerpt(raw, MAX_PROVIDER_TEXT)` | lines 456–460, especially 458 | lines 457–461, especially 459 |
| Semantic provider result assigned after sanitize | lines 465–480, 525–534 (assignment 528) | lines 466–480, 525–535 (assignment 528) |
| JSON export uses `JSON.stringify(report, null, 2)` | lines 643–646 | lines 657–660 |
| Markdown string-list item is direct for strings and JSON.stringify for objects | lines 715–725, especially 721–723 | lines 729–740, especially 735–737 |

The sanitizer runs `excerpt` for both scalar shapes, so normalization occurs before either JSON or Markdown serialization. The report JSON uses pretty JSON encoding. Markdown uses direct string interpolation for top-level list strings; it serializes object items with `JSON.stringify`.

## Reproduction

From the baseline worktree root, with both managed worktrees present:

```sh
node .ws-bridge/evidence/DIALECTIC-GRID-DG07-MD-C0-MATRIX-20261121-8F8278-B/fixture/c0-matrix.mjs \
  /home/user/.ws-bridge/worktrees/dialectic-grid-48c7cf6b/web/analysis.mjs baseline

node .ws-bridge/evidence/DIALECTIC-GRID-DG07-MD-C0-MATRIX-20261121-8F8278-B/fixture/c0-matrix.mjs \
  /home/user/.ws-bridge/worktrees/dialectic-grid-4ca70ac9/web/analysis.mjs candidate
```

Both commands exited 0. No package installation, network, browser, device, or service endpoint was used.

## Evidence inventory and hashes

All paths below are relative to the baseline worktree root and remain within the uniquely owned evidence directory.

| Artifact | SHA-256 |
|---|---|
| `fixture/c0-matrix.mjs` | `c33a7fbe5590fdfa9978830ae0e7e448aa41c5439be122c420624ef87fc13a82` |
| `fixture/baseline-input.json` / `fixture/candidate-input.json` | `9f27ee1905d994de43bf65a9d27362bd5922b93c5c558caa498a983165b92640` |
| `results/baseline-results.json` | `4b95289d47bd83f48e940800d44db65dd0809fcfb133557d5f3f2306faae2508` |
| `results/candidate-results.json` | `2134ae411daa085d264bd79978a4128d71d3535affdc6c1c1b510637866d596d` |
| `results/baseline-provider.json` / `candidate-provider.json` | `25be1867eee4a1d3806611f0f591cf710b708ed915e6f48909349f418e95151a` |
| `results/baseline-markdown.bin` / `candidate-markdown.bin` | `3373ea2fec15306c4281f2c171039b686bc591055f094440cfe1f465294507e0` |
| `results/baseline-byte-dump.tsv` / `candidate-byte-dump.tsv` | `33a5df448295b3402abac2f5a0050f3910b30d09c8c153ad015cbad2fd195632` |
| `results/baseline-SHA256SUMS.txt` | `988203f94d73a859c515586aa64bc1c86e0e8e09933b61a4423c3e3f93799675` |
| `results/candidate-SHA256SUMS.txt` | `c46b9bc32bda19acae5e0980766539eceddc7e59ff9bac427d659164ad5caef8` |

Each TSV has one row per tested codepoint and contains original-input UTF-8 hex, in-memory UTF-8 hex for each shape, raw pre-sanitization JSON.stringify UTF-8 hex for each shape, post-sanitization JSON forms, and the exact Markdown list-item byte sequences for both shapes. The corresponding JSON results retain the individual decoded strings and encoded forms, making the byte dump machine-checkable.

## Scope limitations

- Markdown parser/renderer behavior was not tested. Consumers may strip, hide, replace, or normalize control bytes; this report makes no claim about those downstream effects.
- The test does not revisit Unicode wire decoding, transport accessors, astral characters, or general UI rendering.
- The test covers valid provider objects only. Candidate schema rejection and fallback behavior are delegated separately.
- No source changes were made. Only the owned report and task evidence directory are created.

## Follow-up dispatch status

The OCP catalog prompt was found and verified. Existing OCP siblings were inspected before planning further work. The canonical task record currently reports `terminal / blocked_retriable` because the earlier browser attempt ended without a worker checkpoint. A fresh checkpoint is recorded for this exact task.

The canonical OCP task list was inspected before preparing additional work. The related entries observed were the scalar-fidelity parent (complete), sibling `DIALECTIC-GRID-DG07-MD-TOKEN-RENDER-20261121-8F8278-A` (terminal / blocked-retriable), and this task (terminal / blocked-retriable at inspection time); no duplicate C0 matrix child was present.

Three distinct, fully executable follow-up prompt files are preserved under `followups/` in this evidence directory:

1. `DG07-C0-FOLLOWUP-INDEPENDENT-REPRO-20261121-91A7E2.md` — independent end-to-end matrix reproduction and mutation negatives; SHA-256 `2662448ea4d75c7677514bf0f5088fe299c9df2c9b5004bd30655fcbf0b38b12`.
2. `DG07-C0-FOLLOWUP-JSON-MD-SEAM-20261121-91A7E3.md` — independent JSON/Markdown serialization seam verification; SHA-256 `0d82a5fa61aaf319af8223d37f5c863eb5813f4c6b2910cdada888db31ee7c3c`.
3. `DG07-C0-FOLLOWUP-PROVIDER-SCHEMA-BOUNDARY-20261121-91A7E4.md` — candidate provider schema rejection versus accepted-payload fidelity; SHA-256 `bf7a1697bf879431924fb318b7b5e63b6d0e2e0d5ac4432dd953a78188ac5e23`.

**Dispatch blocker:** this connected projmgrauth tool surface exposes OCP task/catalog reads and task create/transition, but does not expose the canonical `ocp_task_dispatch` or catalog-publish operation required by the fleet contract. The catalog lookup is read-only. Therefore I did not create draft/queued tasks without a published catalog prompt and did not bypass the canonical operator with browser or legacy CLI dispatch. These three unique prompts include the full recursive delegation contract and special campaign rule verbatim; they remain executable for canonical operator admission/dispatch when that capability is available.
