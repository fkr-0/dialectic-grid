# DG07 history: stale analysis sink completion ordering

- OCP: `DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-STALE-PROMPT-20261121-7880B2`
- Parent: `DIALECTIC-GRID-DG07-REPORT-SINK-FU-HISTORY-IDENTITY-20261120-C-20261120-51A822`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e44`; `git diff 25b4265 7f07e44 -- web/app.mjs` empty.
- Scope: host-only, unchanged application source, no browser or remote provider.
- Evidence: `docs/release-review/evidence/07-history-stale-sink-order.test.mjs`.

## Result

**Falsified newest-initiated-wins; observed last-completed-wins.** The two independent `runAnalysis()` continuations both assign the shared `analysisReport` after `await analyzeGrid(...)`, without epoch, request token or identity guard (`web/app.mjs:439-456`). `renderAnalysis()` and both export functions use this same mutable global (`web/app.mjs:361-468`). The earlier completion also re-enables the button in its `finally`, although another handler invocation is pending.

### Deterministic matrix

Each row was tested twice: initial `analysisReport=null` and initial `analysisReport=prior` (eight total).

| Started first | Started second | Completes first | Completes last | Final sink | Newest initiated retained? | JSON + Markdown provenance |
|---|---|---|---|---|---|---|
| Hybrid | Local | Hybrid | Local | Local/newer | yes | newer |
| Hybrid | Local | Local | Hybrid | Hybrid/older | **no** | **older** |
| Local | Hybrid | Local | Hybrid | Hybrid/newer | yes | newer |
| Local | Hybrid | Hybrid | Local | Local/older | **no** | **older** |

In all eight: requests captured initiation-order snapshots 1 and 2, provider values matched the chosen mode, the first completion set `button.disabled=false` while the second was pending, and final export controls were enabled. Direct JSON/Markdown export calls retained the precise winning report object's ID: there was no mixed-report serialization in these settled cases. Previous-report presence did not alter the outcome. No reference retention beyond the final global value was observed or claimed.

## Exact tested/inferred boundary

- **Executed:** `node docs/release-review/evidence/07-history-stale-sink-order.test.mjs` — 8/8 deterministic cases passed, Node host only. Harness extracts the actual `analysisList`, `renderAnalysis`, `invalidateAnalysis`, `runAnalysis`, JSON and Markdown export functions from read-only `web/app.mjs` and evaluates them with minimal fake elements and deferred `analyzeGrid` promises.
- **Executed:** direct invocation of the async handler twice; manually resolved promises in both orders. No fake HTTP requests, npm, browser, UI or actual provider.
- **Inferred, not browser-tested:** ordinary user clicks on a disabled button may not invoke its event listener; a second invocation can nevertheless occur by programmatic call or any unguarded entry point. The host harness proves what happens **if** two invocations overlap, not that ordinary clicking creates overlap.
- **Inferred:** visible summary, semantic section and status text follow each completing continuation. Fake DOM asserts control state and exported bytes, but does not establish real rendering appearance.
- **Not covered:** rejection, report invalidation, live edits, real hybrid HTTP behavior, rapid multi-request queues, accessibility/keyboard event delivery. Existing sibling OCPs `...INVALIDATE-PROMPT-20261121-4C97C1` and `...MUTATION-PROMPT-20261121-B17F45` were inspected as running; do not duplicate their ownership.

## Implications

The final report's provenance is tied to completion order, not the grid snapshot's most recent initiation. An older hybrid result can silently supersede newer local output; conversely an older local result can erase the semantic supplement from newer hybrid output. The JSON and Markdown exports faithfully serialize the stale sink; neither independently detects it.

A possible future design is a monotonically increasing analysis generation tied to workspace revision, with explicit policy for invalidating old reports and pending counts; this document proposes no implementation edits.

## Evidence and follow-ups

The harness prints all eight observed states as JSON to stdout; its source SHA256 is recorded in the OCP checkpoint. Three narrower independent follow-up prompts live under the isolated evidence directory and are to be submitted only through canonical `chatgpt-ops`. These focus on export interleaving, status/exception arbitration, and button handler reentrancy. They do not overlap the already-running mutation/invalidation siblings.
