# DG07 pre-export pending candidate parity (A53C6C)

OCP `DIALECTIC-GRID-07-FU-PREEXPORT-PENDING-FOLLOWUP-CANDIDATE-PARIT-20261121-A53C6C`.
HOST ONLY, no source edits. Isolated detached worktree `dg07-pending-parity-a53c6c`, HEAD `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`; baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`. Parent evidence read at `dg07-preexport-pending-0db2a5/docs/release-review/07-fu-preexport-pending-export-4bb2c1.md` and its mjs/json.

## Reproduction and provenance

`node docs/release-review/07-fu-preexport-candidate-parity-a53c6c.mjs` => PASS 8 executions / 4 byte-and-status comparisons / 16 downloaded payloads. Test SHA256 `f13df08e5dd92153503e40631ab672b1004f65e2876ee76cb1e19d31476cb43d`. JSON SHA256 `701aa1654058482244b26e23aa78a94ad183635ca09458b646a9de4fad8fd3dd`.

The harness `git show`s exact committed `web/app.mjs` handler strings and executes them in VM contexts. It also imports *each revision's exact* `web/analysis.mjs` bytes using a data URL, invoking real `analyzeGrid`, `analysisReportToJson`, and `analysisReportToMarkdown`. `web/app.mjs` SHA256 both revisions `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`; baseline analysis SHA256 `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`, candidate `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`.

Source line anchors: `web/app.mjs:359-364` disables exports only for absent report; `:439-457` starts run, replaces report only after await, and reports failure without clearing it; `:459-469` exports retained report and overwrites status. Candidate `web/analysis.mjs:482-540` computes report and changed provider fallback; `:657-662` starts the real JSON/Markdown formatters. The changed analysis source includes stricter sanitization at candidate `:450-478` and provider fallback at `:526-539`. No handler diff (`git diff 25b4265 7f07e44 -- web/app.mjs` empty); analysis changed.

## Expected versus observed

Expected: initial FIRST report stays reference-identical during pending second run; both exports serialize FIRST; status order analyzing, JSON exported, readable report exported, then local completed or analysis failed; second resolution replaces report with SECOND, rejection preserves FIRST.

Observed: all these assertions PASS in both commits. Exact status strings in JSON evidence; each row below occurs once per revision and has two exports:

| Case | FIRST JSON bytes / SHA256 | FIRST Markdown bytes / SHA256 | Post-settlement |
| --- | --- | --- | --- |
| local resolve | 4341 / `c9d0596d3a56761c458ee2aa0caddd0c06202710d9811123b3fc9241d5995de3` | 1602 / `640650cf44faa685535b74b3806bae92c89d9866e2445d7f0506c7bd84a2cd23` | SECOND, local completion status |
| local reject | 4341 / same above | 1602 / same above | FIRST, failure status |
| hybrid resolve | 4523 / `32a6552a72d08131e02675845e431f586e332dbb88895c268486ca2a40cac730` | 1654 / `e9e6c531e8ae2bacf0978ce5f390030d977c8f95e7ce884d3145f0b6a3cd16fe` | SECOND, local completion status |
| hybrid reject | 4523 / same above | 1654 / same above | FIRST, failure status |

Export MIME/filenames are also compared: `application/json` / `dialectic-grid.analysis.json`, and `text/markdown` / `dialectic-grid.analysis.md`. All status arrays compare deep-equal across revisions.

## Limits and ownership

**Observed:** real per-commit pure analysis and formatters, extracted handler execution, exact content/hash/status parity, one controlled pending promise per case. **Inferred only:** DOM button remains clickable while pending (render condition and no pending rerender); no browser test permitted. The rejection is injected at the *handler* `analyzeGrid` boundary, **not** a genuine provider rejection. Candidate `analyzeGrid` now catches provider failures and demotes to local (`web/analysis.mjs:526-539`), so genuine provider-failure behavior must not be extrapolated from this test.

Duplicate check: sibling OCP follow-ups `...HYBRID-PROVIDER-...21B987` and `...CONVERSION-EXCE-...425CC4` already exist/queued. Their separate provider and conversion ownership is excluded here. The provider/formatter changes are not evidence of changed handler state arbitration. No browser, GPU, npm, endpoints, network Git, push, CI, release, deploy, or destructive cleanup was used.
