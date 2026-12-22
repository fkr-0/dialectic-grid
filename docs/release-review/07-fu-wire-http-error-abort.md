# DG07 — HTTP error-body timeout and cancellation seam

- Durable OCP identity: `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-TIMEOUT-CANCEL-20261120-8C80EE`
- Child scope identity: `DG07-WIRE-HTTP-ERROR-ABORT-20261120-C`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Inspected candidate: `7f07e44`, detached isolated worktree `/home/user/code/dialectic-grid-abort-8c80ee`.
- Original source unchanged. No external network.
- Prior prompt consulted: `docs/release-review/07-followup-stream-budget.md`.
- Executable proof: `node docs/release-review/evidence/07-http-abort-repro.mjs` (Node v26.13.1; exit 0).

## Observations

A fake fetch with timeoutMs=30 yielded the following wall-clock measurements (millisecond scheduling jitter applies):

| Case | Elapsed (ms) | Observed state | Signal aborted | Reader cancel |
|---|---:|---|---|---:|
| Fetch never resolves and ignores signal | 110 | pending | yes | 0 |
| Fetch rejects AbortError on signal | 30 | rejected: AI endpoint timed out | yes | 0 |
| HTTP 429 response.text never resolves | 110 | pending | yes | 0 |
| HTTP 429 response.text rejects AbortError on signal | 30 | rejected: AI endpoint failed with HTTP 429 | yes | 0 |
| HTTP 429 response.text rejects immediately | 1 | rejected: AI endpoint failed with HTTP 429 | no | 0 |
| HTTP 429 with pending reader.read and text never resolves | 110 | pending | yes | 0 |
| HTTP 429 with immediate text | 1 | rejected: AI endpoint failed with HTTP 429: visible failure body | no | 0 |

For the reader.read fixture, the candidate calls `response.text()` and never acquires `response.body.getReader()`; therefore `readCalls=0` and `cancelCalls=0`. This is an **untested path of a proposed streaming implementation**, not evidence that a currently acquired reader is leaked.

## Root cause and limits

At `web/analysis.mjs:607-648`, a timeout callback calls `controller.abort()`, but the awaited `fetchImpl` or `response.text()` is not raced against an independent deadline. A transport or fake source that ignores `AbortSignal` leaves the promise pending forever. The existing non-OK branch catches all exceptions thrown by `response.text()`, so a signal-respecting body read that rejects `AbortError` gets transformed into an HTTP status error, **not** `AI endpoint timed out`. The HTTP error detail is interpolated into a thrown error; downstream handling may sanitize it, but the provider method itself does not.

When a request finishes or rejects before its deadline, its `finally` clears the timer; when a source never settles, `finally` is never reached and the timeout fires once then the unresolved operation remains. The test observed the abort flag, not the timer handle itself. Native fetch/streams may behave differently; this is deterministic injected-transport evidence.

## Bounded patch recommendation (not applied)

1. Establish a monotonic bounded deadline promise and race the entire fetch-and-body-read operation against it, not only the fetch promise. On deadline set a timeout-specific outcome, abort the controller and reject the outer operation even if the source ignores abort.
2. For a streaming implementation, acquire one reader, enforce byte cap incrementally on both success and 4xx error bodies, cancel a pending reader on deadline/size overflow/parse failure, and release its lock in guarded cleanup. Do not await a non-cooperative `cancel()` indefinitely during terminal error cleanup.
3. Preserve the timeout outcome when aborting an in-flight HTTP error-body read. Do not swallow AbortError in the non-OK detail extraction. Bound and sanitize error details; preferably avoid exposing raw remote body to callers.
4. Wire callers' cancellation signal (if supported) into this policy, and distinguish caller-cancel from deadline expiration while keeping credentials and response bodies out of user-visible errors.
5. Add fake-fetch tests with ignoring and respecting sources, explicit pending reader.read, late response, cancellation rejection, and near-timeout racing. Check timer disposal on every settled branch. Keep the local deterministic analysis unaffected.

## Three independent follow-ups

- `DG07-ABORT-FU-READER-CANCEL-20261120-A`: pending streaming reader, cancellation and lock cleanup.
- `DG07-ABORT-FU-ERROR-PRIVACY-20261120-B`: HTTP status/body privacy and deadline precedence.
- `DG07-ABORT-FU-TIMER-LIFECYCLE-20261120-C`: timer cleanup and near-deadline races.

Canonical `chatgpt-ops run` dispatch exit 0; operator emitted `sent 3325b @projmgrauth -> running`, `sent 66c20 @projmgrauth -> running`, `sent 5a33d @projmgrauth -> running` respectively. These are dispatch receipts, not worker verification/completion. All three retain separate OCP identities and must be collected and reviewed independently.

Existing release test: `node --test tests/web_analysis_release.mjs` — 5 passed, 0 failed. No source changes.
