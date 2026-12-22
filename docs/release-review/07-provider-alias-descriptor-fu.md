# DG07 provider alias, descriptors and getters — host-only falsification

- Assigned OCP: `DIALECTIC-GRID-20261121-01-DESCRIPTOR-GETTER-4D20D5-20261121-6FC4D1`
- Parent: `DIALECTIC-GRID-07-HISTORY-MUTATION-PROVIDER-REPORT-ALIAS-20261121-4D20D5`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e44`
- Execution: Node v26.13.1, host only, no fetch or browser.
- Reproduce: `node tests/dg07_provider_alias_descriptor_fu.mjs`
- Evidence: `docs/release-review/07-provider-alias-descriptor-fu.evidence.json`
- Source SHA256 (web/analysis.mjs): baseline `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`; candidate `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`.
- Evidence SHA256: `7f742639602f7098201ca8d13cf4b9ef99be53c22b1f1461ddd281a6ee9c75da`.

## Results

Eight self-contained scenarios, each run independently per SHA with fixed snapshot and timestamp. JSON and Markdown hashes are independent. Null hashes mean export threw or analysis rejected, not an untested path; full per-case SHA256 and errors are in the evidence JSON.

| Case | Baseline | Candidate | Classification |
|---|---|---|---|
| sync-getter-throw | both exports throw `grid-title-getter` | same | HIGH, exported localReport getter executes |
| await-getter-throw | both exports throw `coordinate-getter` | same | HIGH, awaited provider can poison later export |
| proxy-counters | JSON `89a17cf3…`, MD `c314f0a1…` | identical | proxy alias retained; counters case does not establish trap count during export |
| nonenumerable-descriptor | JSON `a9ac71ca…`, MD `5643eab2…` | identical | report title mutated; JSON omits nonenumerable title; Markdown reads value |
| own-getter-provider | analysis rejects | local fallback; JSON `06590b8b…`, MD `981155d0…` | candidate contains provider-result getter exceptions |
| await-proxy-throw | JSON `f318c41b…`, MD throws `cells-filter-trap` | same | HIGH, exporter diverges on proxy trap |
| own-tojson-poison | JSON `33ed31a1…`, MD `ad84bbeb…` | identical | CRITICAL, JSON output replaced cell object via malicious toJSON |
| provider-array-getter | analysis rejects | local fallback; JSON `06590b8b…`, MD `981155d0…` | candidate contains provider-result getter exceptions |

## Source provenance

- Baseline `web/analysis.mjs:477-525`: report is passed as `localReport: report` to `provider.analyze`; no clone/freeze; sanitization after awaited call.
- Candidate `web/analysis.mjs:482-537`: same shared report passed at line 528; catch at 529-534 handles provider *exceptions* but does not revert mutations to `report`.
- Baseline `web/analysis.mjs:465-474` and candidate 466-479: provider result accessor evaluation occurs during sanitization. Candidate catch intercepts exceptions.
- Shared `web/analysis.mjs:650-730` (candidate line numbers may shift): Markdown export traverses local `report.grid.title`, `report.cells.filter`, `report.cells[].coordinate`. JSON exporter serializes report; `JSON.stringify` invokes own `toJSON`.
- `web/app.mjs:459-469`: UI exporter handlers do not locally catch conversion errors; excluded from host-only UI testing.

## Scope and limitations

The tested provider is a supplied JavaScript object, not the built-in HTTP provider. This proves an in-process untrusted/custom provider contract boundary, not direct remote JSON execution. A well-formed JSON-only network provider cannot transmit function-valued getters or proxies by ordinary JSON. The proxy counter case preserves identity but its internal counter is not surfaced; it should not be construed as quantified access evidence. No UI or network tests, source edits, device operations or claims about real user exploitation.

## Proposed focused follow-ups

1. Isolate JSON `toJSON` serialization poison with byte-exact surviving/omitted fields.
2. Independently falsify getter/descriptor mutation before and after `await`, including report identity.
3. Separate Proxy `ownKeys`/`get`/iterator failures, export partial order and exception propagation without UI sink work.
