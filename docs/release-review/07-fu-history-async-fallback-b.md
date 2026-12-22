# DG07 History Async Fallback B — independent host-only review

- OCP: `DIALECTIC-GRID-DG07-HISTORY-ASYNC-RACE-4C97C1-A-FALLBACK-20261121-D16B98`
- Parent: `DIALECTIC-GRID-ASYNC-RACE-20261121-FC391E`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`; candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Execution: `node --test tests/07-fu-history-async-fallback-b.mjs` → **12 passed, 0 failed**, Node built-in test runner, no browser/network/npm/device/source edits.
- Parent report `docs/release-review/07-fu-history-async-race-4c97c1-a.md` and parent test `tests/07-fu-history-async-race-4c97c1-a.mjs` absent from candidate checkout; no claim of reviewing them.
  
## SHA256 (full file bytes)

| Ref | web/analysis.mjs | web/app.mjs |
|---|---|---|
| 25b4265 | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` | `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4` |
| 7f07e44 | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` | `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4` |

## Source chain, precise citations

- Candidate `web/analysis.mjs:482–536` constructs the local report synchronously, then awaits provider at **528**. Catch **529–534** returns local-only mode, null semanticProvider and a bounded generic providerError. `web/analysis.mjs:466–479` rejects unexpected/missing provider fields. Baseline comparison (git diff) has neither catch nor strict schema validation.
- Both versions have identical `web/app.mjs` (same SHA). `web/app.mjs:434–436` invalidates by clearing the global sink. `web/app.mjs:439–456` directly assigns any completed awaited report into global `analysisReport` at **444**, without run ID, workspace identity or revision check. Export enablement follows non-null sink (`web/app.mjs:359–364`); subsequent JSON/Markdown export reads it (`web/app.mjs:459–468`).
- Invalidation call sites: `web/app.mjs:628–653` edit, `686–705` resize, `711–724` import.

## Deterministic evidence matrix

| Test | Fixture | Observed candidate | Baseline distinction |
|---|---|---|---|
| 01 | deferred AbortError | local fallback, timeout attribution | rejects |
| 02 | deferred connection rejection | local fallback | rejects |
| 03 | null provider response | local fallback | rejects |
| 04 | response missing required fields | local fallback | permissively accepts |
| 05 | response with foreign field | local fallback | permissively accepts |
| 06 | slow valid reply after simulated invalidation | old rev 1 still returned | app race applies to both |
| 07 | slow rejected provider after simulated invalidation | old rev 1 fallback still returned | app race; baseline rejects |
| 08 | old rejected/new successful, new settles first | older rev 1 overwrites new rev 2 in modeled sink | candidate regression opportunity |
| 09 | old successful/new rejected, new settles first | older rev 1 hybrid overwrites rev 2 fallback | app race |
| 10 | old rejected/new successful, old settles first | final rev 2, order-dependent | app race |
| 11 | secret-bearing rejection | generic error, local totals unchanged | candidate fallback |
| 12 | provider missing analyze method | local fallback | rejects |

**Observation boundary:** Tests 01–05, 11–12 exercise the real `analyzeGrid` functions in both Git revisions. Tests 06–10 exercise real `analyzeGrid` promises but a *modeled assignment sink*, not a DOM/browser invocation of `runAnalysis`. The source's unguarded assignment proves the corresponding app vulnerability by static control flow, but no browser-visible reproduction is claimed. Test 06–07's invalidation is simulated by changing current revision while an old snapshot remains in flight; no real workspace mutation is invoked.

## Decision

**Fallback correctness: PASS (bounded)** — provider failures preserve local scores and cell findings. **Async report freshness: FAIL (source-grounded)** — the candidate's fallback creates an additional stale report completion path. A failed remote call can now overwrite the null sink after invalidation and reenable exports, unlike baseline's thrown exception.

## Recommended changes (not implemented)

1. Capture a monotonic run generation and workspace fingerprint/revision before analysis, then commit the resolved report only when both still match. Increment generation on edit, resize, import and every new run. Avoid relying on `AbortController` alone; providers can ignore abort.
2. Preserve exact behavior for no-op edits; no false invalidation. Ensure old errors and `finally` blocks cannot reset a newer run's button/status.
3. Add DOM-level host tests for export-disabled state after invalidation, rejected provider, overlapping resolution order and same-revision distinct imported grids. Keep JSON/Markdown export freshness tied to the accepted report identity.
4. Independently verify exceptional accessor/thenable provider semantics and semanticProvider poisoning separately; catch scope currently captures provider exception but not all possible rendering exceptions.

## Operator follow-up state (2026-11-21 UTC)

Three actual canonical `chatgpt-ops run` attempts created prompt-backed tasks, each **queued, not delivered**. Native receipts say `dispatch_failure_stage: pre-delivery`, `delivery_confirmed: false`, and `ABC RPC remote error: no free live slot in fleet chatgpt`:

1. `DIALECTIC-GRID-07-FU-HISTORY-ASYNC-FALLBACK-SINK-COMMIT-B-20261121-413D50`
2. `DIALECTIC-GRID-07-FU-HISTORY-ASYNC-FALLBACK-RUN-ARBITRATION-B-20261121-F48909`
3. `DIALECTIC-GRID-07-FU-HISTORY-ASYNC-FALLBACK-PROVIDER-EDGE-B-20261121-AE9894`

Executable prompt sources are in `docs/release-review/prompts/07-fu-history-async-fallback-*-b.md`. Retry only these exact identities through the canonical operator when fleet capacity becomes available; do not duplicate. No browser/resource cleanup was performed.
