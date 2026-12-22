# DG07 cancel/fetch abort gap — baseline B

- OCP: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-FETCH-ABORT-GAP-20261121-20261121-8A7F15`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: host-only, read-only production sources; only this report and its matching test modified.
- Command: `node --test docs/release-review/07-fu-cancel-fetch-abort-gap-B.test.mjs`
- Result: **7 passed, 0 failed**, exit 0.
- Source SHA256 (`web/analysis.mjs`): `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`

## Race observations

| Boundary | Baseline evidence | Gap |
| --- | --- | --- |
| Pre-aborted entry | `analyze` takes only `snapshot, localReport`; creates a fresh controller internally | External pre-aborted signal impossible to inject through public API |
| Between signal precheck and listener add | Neither external signal precheck nor abort listener exists | No baseline listener race; candidate behavior UNKNOWN |
| Synchronous `fetchImpl` reentrancy | Synchronous throw named AbortError maps to `AI endpoint timed out`; synthetic abort event plus rejected AbortError likewise | Origin of AbortError not distinguished |
| Immediately before body read | Body `TypeError` preserved; `AbortError` maps to timeout by catch name | Real timeout versus cancellation provenance UNKNOWN |
| Timeout | Timer calls `controller.abort()`; finally clears timer after settle | Abort does not force uncooperative fetch promise to settle; child watchdog exit 22 |
| Handler removal | Baseline installs no abort handler; timeout handle cleared in finally | Exact removal counts for candidate UNKNOWN |

## Oracle and limits

The tests assert observed error classes and messages, not merely the presence of rejection. A child process with an 80 ms watchdog and 1500 ms parent limit proves the uncooperative fetch case without hanging the suite. Synthetic abort event dispatch is **not** equivalent to setting `signal.aborted`; the test explicitly checks this distinction. Timeout precedence when a non-AbortError races with abort, and exact listener add/remove ordering, remain **UNKNOWN** for future cancellation-aware implementations.

## Independent follow-up fields

1. **Precheck/listener atomicity**: instrument a cancellation-aware candidate using a tracked AbortSignal; prove abort in the precheck→registration gap cannot be lost, with exact add/remove counts. Separate test/report ownership.
2. **Body-read cancellation provenance**: exercise response.json/text pending at abort and mixed HTTP/body errors; assert cancellation vs timeout precedence with rejection oracle. Separate test/report ownership.
3. **Synchronous fetch reentrancy and watchdog**: compare baseline/candidate under synchronous throw, event dispatch, real abort, thenable assimilation and never-settling fetch; capture SHA256 transcript and bounded child-process exit. Separate test/report ownership.

These are proposals, **not dispatched tasks**. No authenticated catalog creation/dispatch capability has been demonstrated in this session.
