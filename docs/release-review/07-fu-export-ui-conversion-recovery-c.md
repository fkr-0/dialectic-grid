# DG07-C1 UI conversion exception recovery (C)

- OCP: `DIALECTIC-GRID-07-EXPORT-CONVERSION-C1-UI-HANDLER-20261121-EEDC0B`
- Parent: `DIALECTIC-GRID-DG07-EXPORT-FAILURE-CONVERSION-20261121-C1-20261121-0320DA`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a` (isolated detached worktree)
- Scope: synchronous report conversion exception at the **actual UI handlers**, not download transport or browser.

## Evidence

1. `web/app.mjs:459-463` and `:465-469`: both handlers return early for null report; otherwise conversion is the argument to `download`. Neither has a `try/catch` or any button mutation; the only success `status` follows the download call.
2. `web/app.mjs:363-364`: enabled/disabled flags are derived from `!analysisReport` during `renderAnalysis`, never during export. `web/app.mjs:434-436` is the explicit invalidation path, absent from the export handlers.
3. `web/app.mjs:439-457`: analysis computation itself has `try/catch/finally`, but that exception boundary is distinct from the two synchronous export handlers.
4. `web/app.mjs:740-741`: both functions are installed as click callbacks.
5. `tests/07-fu-export-ui-conversion-recovery-c.mjs`: source-sliced **actual handler text** in `node:vm`; converter stubs throw before `download`, then succeed on retry. No browser, Blob, URL, or link transport is exercised.

## Deterministic results

`node tests/07-fu-export-ui-conversion-recovery-c.mjs`: **16/16 passed** (Node-only).

| Observation | JSON | Markdown |
| --- | --- | --- |
| Conversion exception escapes handler | yes | yes |
| Analysis report reference survives | yes | yes |
| Download callback invoked on failure | no | no |
| Error or success status posted on failure | no | no |
| Export-button `disabled` changed by handler | no | no |
| Later retry succeeds against the same report | yes | yes |
| Success status posted after retry | yes | yes |

The buttons' initial enabled state is an explicit VM fixture; the real handlers do not touch either button. The fixture does not claim full DOM rendering. The VM `assert.throws` models a direct synchronous callback invocation, not browser-specific uncaught-exception presentation.

## Risk and disposition

**Confirmed UX reporting gap:** conversion failure leaves the prior UI status unchanged (no error status), while the analysis and enabled export buttons remain available for retry. The conversion fault does not itself invalidate the analysis. No source fix is made here because this independent review owns regression evidence only.

Distinct follow-up seams: convert-once success/failure call ordering, null-report no-op after invalidation, and exception type / error-status contract. These should be tested independently without overlapping transport-failure ownership.
