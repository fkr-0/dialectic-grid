# DG07-C1-B — malformed Markdown report conversion

- OCP: `DIALECTIC-GRID-07-EXPORT-CONVERSION-C1-MARKDOWN-MALFORMED-20261121-97DBD8`
- Parent: `DIALECTIC-GRID-DG07-EXPORT-FAILURE-CONVERSION-20261121-C1-20261121-0320DA`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-fae345ce`
- Scope: host-only, Node v26.13.1, in-memory mutations, no source edits or browser use.
- Invocation: `node --input-type=module -e '<harness>'`; import `analysisReportToMarkdown`, `ANALYSIS_SCHEMA` from `./web/analysis.mjs`; build a minimal well-formed one-cell report independently for each case, mutate one property, invoke export, record exception or Markdown tail. All 24 cases executed, process exit 0.

## Exact source evidence

- `web/analysis.mjs:1,19-20`: schema string and string normalization.
- `web/analysis.mjs:639-649`: only the top-level schema is checked; nested values not validated.
- `web/analysis.mjs:650-669`: metadata and summary interpolation without type validation.
- `web/analysis.mjs:671-682`: `cells.filter` and nested field access.
- `web/analysis.mjs:684-712`: arbitrary nested iterable iteration.
- `web/analysis.mjs:715-729`: provider `Object.entries` and `JSON.stringify`, engine limitations iteration.
- `web/app.mjs:467`: markdown conversion is called before `download`; a conversion throw prevents download.
- `tests/web_core.mjs:269-274`: nominal Markdown assertions; malformed nested collections not covered there.

## Deterministic outcomes (24)

| Case | Mutation | Observed outcome | Classification |
|---|---|---|---|
| 01 sparse-hole | `cells = new Array(2)` | Markdown without cells | misleading output |
| 02 sparse-populated-hole | `cells = [validCell,,]` | Markdown includes only existing cell | silent omission |
| 03 null-cell | `cells = [null]` | TypeError reading `populated` | throw |
| 04 null-cells | `cells = null` | TypeError reading `filter` | throw |
| 05 object-cells | object with `filter() => []` | Markdown without cells | misleading output |
| 06 filter-proxy-throws | proxy `get(filter)` throws | Error: filter trap | throw |
| 07 filter-result-iterator-throws | filter result with throwing iterator | Error: iterator trap | throw |
| 08 populated-getter-throws | cell `populated` getter throws | Error: populated trap | throw |
| 09 coordinate-null | `coordinate = null` | TypeError reading `row` | throw |
| 10 layer-null | `layers.thesis = null` | TypeError reading `text` | throw |
| 11 findings-null | `structure.findings = null` | TypeError reading `length` | throw |
| 12 findings-iterator-throws | length 1, throwing iterator | Error: findings iterator trap | throw |
| 13 counterargs-string | `counterarguments = "literal"` | seven separate `- <character>` bullets | misleading output |
| 14 fallacies-nonarray | iterable object length 1 | plausible fake fallacy item | misleading output |
| 15 engine-limitations-null | `engine.limitations = null` | TypeError not iterable | throw |
| 16 field-symbol | thesis text is Symbol | TypeError cannot convert Symbol to string | throw |
| 17 field-object | thesis text object with custom toString | injects `text-as-object` | misleading output |
| 18 metadata-getter-throws | `grid.revision` getter throws | Error: revision trap | throw |
| 19 sequence-getter | strength score returns incrementing number | Markdown reports `1/100` | misleading output/nonrepeatability |
| 20 semantic-provider-bigint | provider items contains `1n` | TypeError JSON BigInt | throw |
| 21 semantic-provider-circular | provider items contains self-referential object | TypeError circular JSON | throw |
| 22 semantic-provider-tojson-throws | provider item `toJSON` throws | Error: toJSON trap | throw |
| 23 semantic-provider-array-hole | provider items is `[,]` | renders `- undefined` | misleading output |
| 24 semantic-provider-iterator-trap | proxy over provider array throws during iteration | Error: provider iterator trap | throw |

**Total: 16 throwing, 8 returning output; 24/24 reached the conversion call.** No expectation that malformed inputs are necessarily reachable from normal `analyzeGrid` output. These are adversarial boundary tests.

## Interpretation

- Exceptions are not handled inside the converter. Because `web/app.mjs:467` evaluates the conversion before calling `download`, the Markdown download invocation does not start on these throws.
- A returned Markdown string is not proof of valid report semantics. Sparse entries and duck-typed collections may silently suppress cells; string iterables split into one-character suggestions; provider holes become `undefined` bullet text.
- User-defined getters and iterable traps execute during export; the schema gate does not freeze or deep-copy report data. This is a robustness issue even when the provider report shape is documented.
- Case 19 has only one getter read in this path; the observed score `1` demonstrates execution of getter, not a proven second-read inconsistency.
- No browser delivery state, UI toast handling, JSON export behavior, or production input reachability is claimed here.

## Follow-up ownership

1. Independent sparse-array/null-array contract regression test and acceptable converter behavior.
2. Hostile accessor/Proxy iteration trace and exception propagation/recovery seam.
3. Provider nested-array serialization fidelity and Markdown semantic injection review.

Follow-up workers must preserve this baseline and remain host-only; no main/source edits, no browser/GPU/npm/device/network/push/CI/deploy/cleanup/next.md.
