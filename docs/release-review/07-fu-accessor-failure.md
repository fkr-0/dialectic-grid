# DG07-ENV-ACCESSOR-FAILURE-FALLBACK-20261120-E

- OCP: `DIALECTIC-GRID-07-FU-TRANSPORT-ACCESSOR-FAILURE-PROMPT-20261120-E1CDCF`
- Parent: `DIALECTIC-GRID-DG07-FU-TRANSPORT-SHAPE-CONTRACT-20261120-20261120-E2B2BB`
- Scope: HOST ONLY, offline fake fetch, isolated worktree `25b4265de3afcd0847f22a4fe389b73e6662857a`; compare `7f07e44`. No implementation/source edits.

## Reproduction

```sh
git status --short
git show 7f07e44:web/analysis.mjs | nl -ba | sed -n '575,665p'
nl -ba web/analysis.mjs | sed -n '570,660p'
node --test docs/release-review/07-fu-accessor-failure.test.mjs
```

Result: **24 tests / 24 pass / 0 fail** (12 cases each on both revisions). Earlier exploratory run had 17 pass / 7 fail because the test incorrectly assumed the baseline itself gracefully handled unavailable JSON accessors; corrected the expectations to assert rejection. No real network calls.

## Matrix

| Success-status fake response | 25b4265 | 7f07e44 | Classification |
| --- | --- | --- | --- |
| `text()` throws with valid `json()` | hybrid-api | local | Accessor regression |
| `text()` returns undefined, valid `json()` | hybrid-api | local | Invalid text value, valid alternate |
| `text()` returns null, valid `json()` | hybrid-api | local | Invalid text value, valid alternate |
| `text()` returns object, valid `json()` | hybrid-api | local | Invalid text value, valid alternate |
| text-only valid JSON string | throws | hybrid-api | New compatibility |
| no text, `json()` throws | throws | local | Unavailable decoder |
| neither text nor json | throws | local | Unavailable capability |
| response null | throws | local | Unavailable response |
| response undefined | throws | local | Unavailable response |
| no text, json returns undefined | throws | local | Invalid payload |
| no text, json returns null | throws | local | Invalid payload |
| text malformed, valid json available | hybrid-api | local | Malformed chosen body; precedence policy belongs to dual-accessor child |

All implementation cases preserve `grid.populatedCells=1`, `cells.length=1`, and `engine.mode` either `local` or `hybrid-api`; errors containing `credential-token-DO-NOT-ECHO` are absent from report serialization. Test assertion currently checks `cells[0].thesis===undefined`, a derived-report property, **not** direct equality of snapshot text; local cell persistence is demonstrated by cell count and populated count. No direct UI state/mode transition was exercised.

## Source evidence / smallest correction

- Baseline `web/analysis.mjs:617-628`: non-OK branch uses text; successful response directly awaits `response.json()`.
- Implementation `7f07e44:web/analysis.mjs:629-642`: non-OK branch remains separate; success path chooses `text()` whenever callable, otherwise `JSON.stringify(await response.json())`; unvalidated `raw.length` then `JSON.parse(raw)`.
- `web/analysis.mjs:477-523` local report is computed first, provider errors are handled by local fallback.

Recommendation: keep `text()` as the preferred successful-body channel where policy requires exact bytes, but when that accessor **throws** or returns a non-string, separately validate `json()` as a compatibility alternative; if neither is usable, raise a bounded generic capability error (then local fallback). A syntactically invalid *string* returned by `text()` is malformed-body evidence, not mere capability absence; do **not** silently replace that evidence with `json()` without an explicit precedence policy. Preserve byte limits and avoid propagating raw accessor errors or credential text into the UI/report.

## Existing child coverage

The OCP fleet already has running `DG07-ENV-DUAL-ACCESSOR-PRECEDENCE-20261120-D` and separate HTTP error-status and multipart discriminator children. This review intentionally avoids adjudicating competing valid accessors, HTTP errors, and multipart body grammar.

## Limitations

The test exercises `analyzeGrid` and the provider only, not DOM/UI, asynchronous state races, or an actual browser fetch Response. It proves behavior at these two Git trees only.
