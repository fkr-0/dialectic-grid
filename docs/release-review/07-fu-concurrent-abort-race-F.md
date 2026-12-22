# DG07 concurrent abort/parse race F

- OCP: `DIALECTIC-GRID-20261121-DG07-LISTENER-ABORT-AFTER-RESOLUTION-F-20261121-47C4B8`
- Follow-up: `DG07-LISTENER-BALANCE-CONCURRENT-F-20261121`
- Parent: `DIALECTIC-GRID-DG07-CANCEL-LIFECYCLE-FU-C-LISTENER-BALANCE-20261121-DB6132`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Command: `node --test docs/release-review/07-fu-concurrent-abort-race-F.test.mjs`
- Result: **4 tests, 4 passed, 0 failed, 0 cancelled, 0 skipped**.
- Offline injected fetch only; no production changes, network calls or commits.

## Interleaving evidence

1. Four concurrent requests resolve JSON, reject fetch, return HTTP 503 and resolve another JSON, respectively. Outcomes preserve call isolation and distinct signal identities.
2. Three simultaneous successful fetch responses with deferred `json()`: first resolves before timeout, while the other two abort. Their body promises do not settle merely because signals abort; explicitly injected late `AbortError` maps to timeout and ordinary late JSON error remains ordinary.
3. Concurrent HTTP 400 `text()` pending and successful JSON: only the text request aborts, and its late `AbortError` is swallowed by the HTTP-diagnostic handler; HTTP 400 remains the outcome.
4. Two delayed fetches: the abort-aware synthetic transport rejects on abort (mapped to timeout); an abort-ignoring fetch later resolves successfully *despite the aborted signal*. This falsifies an assumption of bounded cancellation based on `controller.abort()` alone.

## Listener attribution

The provider in `web/analysis.mjs` constructs a fresh controller per analyze invocation but does **not register application-owned abort listeners**. Application attribution: **0 add / 0 remove per signal**. The harness deliberately adds exactly one *synthetic transport* listener to each signal and explicitly detaches it after settlement: **1 add / 1 remove, active 0 per signal**, across all four scenarios. The synthetic counts do not measure Node native fetch/undici internals. Timeout cleanup clears the application's timer but cannot remove transport-owned listeners.

The initial test execution failed 3/4 due to a harness-level `PromiseRejectionHandledWarning`: a rejection was observed too late. The final scenario attaches `Promise.allSettled` before advancing the timer. Subsequent run: 4/4 pass. No production defect is inferred from that harness error.

## Remaining gaps / falsification limits

- The test explicitly resolves or rejects non-cooperative deferred fetch/body promises after abort to avoid hanging the test process; it **does not establish any bounded timeout** for ignored abort or hung `json()`/`text()`. This is a substantive application-level deadline gap.
- Synthetic signal instrumentation cannot prove native-fetch listener balance, clone/tee ownership, stream cancellation, real event-loop scheduling, or process resource retention.
- The timer duration is short and deterministic outcomes depend on explicitly deferred promise settlement, not an exhaustive scheduler-state exploration.
- Future integration should enforce an outer bounded deadline across fetch and body parsing while preserving HTTP error taxonomy and handling late rejections, then repeat with real native Fetch.

## Reproduction and artifact integrity

Run the exact test command above and `sha256sum docs/release-review/07-fu-concurrent-abort-race-F.test.mjs docs/release-review/07-fu-concurrent-abort-race-F.md`. Hashes are recorded in the OCP checkpoint after final edits.
