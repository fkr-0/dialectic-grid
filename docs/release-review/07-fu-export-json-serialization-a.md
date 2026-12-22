# DG07 JSON export serialization integrity — independent follow-up A

- Canonical OCP: DIALECTIC-GRID-07-EXPORT-CONVERSION-C1-JSON-SERIALIZATION-20261121-B1365D
- Parent: DIALECTIC-GRID-DG07-EXPORT-FAILURE-CONVERSION-20261121-C1-20261121-0320DA
- Original baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e44`; isolated worktree based on baseline; source/main untouched.
- Scope: Node-only serialization checks; no browser, device, network, npm or deployment.
- Evidence: `node tests/web_analysis_json_serialization_fu.mjs` → **PASS 16/16**.

## Exact source chain

1. Baseline `web/analysis.mjs:643-645` checks only `report.schema === ANALYSIS_SCHEMA`, then concatenates `JSON.stringify(report, null, 2) + "\\n"`.
2. Candidate `7f07e44:web/analysis.mjs:657-659` retains the same serialization operation (line shift only). The candidate's provider sanitization changes at `web/analysis.mjs:448-485` and provider catch at `:523-543` do not add export-time deep value integrity.
3. Baseline `web/app.mjs:459-463`: JSON conversion is called before `download` and the success status, without a conversion catch. Candidate leaves `web/app.mjs` unchanged (confirmed with `git diff --stat 25b4265 7f07e44`).

## Deterministic observations (same on both revisions)

| Input mutation after schema creation | Outcome | JSON integrity |
|---|---|---|
| ordinary finite number | retained | valid |
| nested BigInt / array BigInt | throws TypeError | no export |
| NaN / Infinity / -Infinity property | silently becomes null | valid but lossy |
| undefined object property | silently omitted | valid but lossy |
| undefined array element | silently becomes null | valid but lossy |
| Symbol object property | silently omitted | valid but lossy |
| Symbol array element | silently becomes null | valid but lossy |
| nested toJSON returning string | replaces subtree | valid but semantically corrupted |
| nested toJSON throwing | throws | no export |
| circular object / array | throws TypeError | no export |
| root toJSON returning replacement object | entire schema/report replaced | valid JSON, invalid report |
| root toJSON returning undefined | literal `undefined` plus newline | **invalid JSON** |

The test asserts results with real exported `analysisReportToJson` and parses every expected valid JSON result. The root `toJSON` behavior is particularly important: schema check precedes replacer invocation, and no subsequent parse/schema validation exists. These are *in-memory non-JSON inputs*, not necessarily reachable through normal UI-produced reports; reachability requires separate provenance investigation.

## Risk and remediation boundary

- Serialization integrity: **FAIL** under adversarial/non-JSON report values on baseline and candidate, though ordinary JSON-shaped reports serialize correctly.
- Conversion throw: exception escapes `exportAnalysisJson`; the handler itself gives no failure status.
- Silent coercion: output may parse cleanly while losing or substituting semantic data.
- No source fix in this task. Suggested independent follow-ups: deep-schema/value validation; pipeline reachability and mutable alias investigation; UI conversion exception and artifact seam.

## Reproduction

`node tests/web_analysis_json_serialization_fu.mjs` from this isolated worktree. No npm install needed. The file contains 16 named deterministic cases and does not write generated artifacts.
