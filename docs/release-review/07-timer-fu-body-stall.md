# DG07 timer follow-up: body stall after headers

- OCP identity: `DIALECTIC-GRID-07-TIMER-BODY-STALL-20261120-684F56` (inner scope `DG07-TIMER-FU-BODY-STALL-20261120-C`).
- Candidate: `7f07e44`; baseline named by task: `25b4265`. Source unchanged; offline host-only test.
- Parent report `docs/release-review/07-abort-fu-timer-lifecycle.md` is absent from the candidate tree. Its precise findings were not available in this isolated checkout; this report independently inspects `web/analysis.mjs`.

## Semantics observed

`createOpenAICompatibleProvider().analyze()` arms a `setTimeout(() => controller.abort(), timeoutMs)` before `fetch` and clears it in `finally`, after response-body parsing. Thus the timer **covers headers plus the body-reading attempt**, but is **not a hard deadline**: it only requests cancellation from the transport. A `response.text()` implementation that ignores the signal remains pending beyond the deadline; if it eventually resolves, the provider accepts the success payload or emits the HTTP status error even though the signal was already aborted.

| Headers / body behavior | Observed result |
| --- | --- |
| 2xx, body rejects `AbortError` on timeout | `AI endpoint timed out` |
| Non-2xx, body rejects `AbortError` on timeout | `AI endpoint failed with HTTP <status>` (inner catch suppresses body failure) |
| 2xx, body rejects another error | Original body error propagates |
| Non-2xx, body rejects another error | HTTP status error, no body detail |
| Either status, body ignores abort | Unsettled after timeout; eventual successful body is processed |
| 2xx, late `AbortError` after signal already aborted | `AI endpoint timed out` |

The non-2xx branch suppresses both an abort and ordinary body-read errors, intentionally dropping the diagnostic snippet. This means timeout classification is **status-dependent**; `analyzeGrid()` subsequently sanitizes either failure to a generic local fallback, preserving the local report.

## Reproduction

Run `node --test tests/07-timer-fu-body-stall.mjs` from repo root. The harness uses injected `fetchImpl`, synthetic responses and real short timers; no socket or external request. `Promise.race` bounds the deliberately never-settling body and manually releases it to avoid dangling test operations. Small timing jitter is tolerable because waits exceed the 20 ms timeout.

## Release implication

Do not advertise `timeoutMs` as a strict wall-clock deadline. Native fetch generally honors abort while consuming a body, but arbitrary injected transports need not. If strict guarantees are desired, race the full fetch-and-body pipeline with a rejecting deadline promise, define which event wins at the boundary, and ensure losing promises are handled; preserve HTTP status precedence explicitly if intended. A follow-up should separately verify native fetch and cancellation/reader resource disposal; this harness only establishes the current injected-transport contract.
