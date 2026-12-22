# DG07 export conversion fault C1 — independent host-only review

- **OCP task:** `DIALECTIC-GRID-DG07-EXPORT-FAILURE-CONVERSION-20261121-C1-20261121-0320DA`
- **Parent:** `DIALECTIC-GRID-EXPORT-FAILURE-20261121-647CE2`
- **Scope:** conversion exception vs. UI handler, not network, browser, download transport or external artifact.
- **Worktree:** `/home/user/code/dialectic-grid-export-conversion-c1`, detached `25b4265`; the source/main checkout was not edited.
- **Compared revisions:** `25b4265de3afcd0847f22a4fe389b73e6662857a` and `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.

## Proven result

**Falsified graceful conversion failure on both revisions.** Any exception from `analysisReportToJson` or `analysisReportToMarkdown` propagates synchronously out of its bound click handler. No success status is emitted, no download is invoked, and the report reference remains retained. There is no error status either. The two export buttons are only disabled when `analysisReport` is falsy; failed conversion does not invalidate it. This is **not** an assertion of browser behavior: it is direct execution of the source handlers inside a Node VM with instrumented `download` and `status` doubles.

- `web/app.mjs:359-369`: export-button disabled property is derived from `!analysisReport`.
- `web/app.mjs:439-456`: analysis execution has `try/catch/finally`; export functions do not.
- `web/app.mjs:459-469`: synchronous conversions occur before `download` and success status without any local catch.
- `web/app.mjs:739-741`: handlers are directly registered with click events.
- `web/analysis.mjs:639-650`: JSON validates only `report.schema` then serializes all enumerable fields; Markdown checks schema then traverses nested structure.
- `web/analysis.mjs:671-729`: Markdown filters cells, dereferences nested cell layers/structures, serializes provider objects, and walks engine limitations.

These line citations apply to 25b4265; for the candidate, `web/app.mjs` is byte-identical and the cited export functions of `web/analysis.mjs` have identical content and line numbers.

## Deterministic evidence

Run (no install, network, browser or external process except local Git inspection):

    node tests/07-export-conversion-c1.mjs

Observed:

    25b4265 cases 12 conversions 24
    7f07e44 cases 12 conversions 24
    PASS 48

The harness imports each committed `web/analysis.mjs` from `git show` as an ES module, generates a valid one-cell report with fixed timestamp via the authentic `analyzeGrid`, mutates one case at a time, then checks **both direct converters** and **the exact source export-handler body** under `node:vm`. Its assertions cover thrown/non-thrown classification, whether download/status callbacks occur, and retention of the original report reference.

| Injection | JSON | Markdown | Observed consequence |
|---|---|---|---|
| Unsupported schema | throws | throws | precondition error |
| Null grid | succeeds | throws | JSON preserves malformed report |
| Missing engine | succeeds | throws | Markdown dereference |
| Null cells | succeeds | throws | Markdown filter |
| Null cell element | succeeds | throws | Markdown filter predicate |
| Null cell layers | succeeds | throws | Markdown field traversal |
| Cyclic semantic-provider item | throws | throws | both reach JSON.stringify of cycle |
| Cyclic unused extra field | throws | succeeds | JSON sees extra fields; Markdown ignores them |
| Throwing schema getter | throws | throws | precondition access |
| Throwing grid getter | throws | throws | JSON walks value; Markdown accesses title |
| Throwing nested totals getter | throws | throws | JSON walks totals; Markdown accesses average |
| Throwing provider object getter | throws | throws | JSON serialization in both formats |

Each *throws* case in the handler yields zero download calls and zero status calls; *succeeds* cases yield one each. The handler never clears the report, and neither handler touches disabled state. There is therefore a latent repeated-click failure: an existing report can keep both export buttons enabled after conversion is impossible.

## Content hashes (SHA-256)

| Revision | File | Hash |
|---|---|---|
| 25b4265 | `web/app.mjs` | `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4` |
| 7f07e44 | `web/app.mjs` | `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4` |
| 25b4265 | `web/analysis.mjs` | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| 7f07e44 | `web/analysis.mjs` | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |

The candidate modifies provider-related internals elsewhere in analysis.mjs; conversion is unchanged. The test does not prove that malformed state is reachable from ordinary UI input or a well-behaved provider, nor simulate DOM event dispatch or browser console reporting. It establishes the exception boundary **if** such a report reaches the handler. A robust resolution would catch conversion failures per export handler, emit an error status, and avoid claiming success; independently validate report shape before exporting if malformed-report prevention is required.

## Child ownership

Three independent follow-ups are scoped to JSON non-JSON values, Markdown malformed nested cells, and UI recovery after failure. Their canonical prompt source files are:

- `agent-prompts/07-export-conversion-c1-json-serialization.md`
- `agent-prompts/07-export-conversion-c1-markdown-malformed.md`
- `agent-prompts/07-export-conversion-c1-ui-handler.md`

Do not infer worker completion from dispatch. Check each OCP task's receipt, checkpoint and resulting artifacts before integrating.

## Safety

All tests are deterministic host-only Node/Git. No browser, device, GPU, npm, network tests, CI, push, deployment or source/main mutations. No `next.md` replacement.
