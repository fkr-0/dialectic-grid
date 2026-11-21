# DG07 — HTTP 429 reader cancellation and abort ordering

- OCP: `DIALECTIC-GRID-DG07-ABORT-FU-READER-CANCEL-20261120-A-20261120-9E898D`
- Parent: `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-TIMEOUT-CANCEL-20261120-8C80EE`
- Baseline: `25b4265`; candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.
- Scope: host-only, isolated worktree, source untouched. No real HTTP requests.
- Parent evidence requested: `docs/release-review/07-fu-wire-http-error-abort.md` was **absent** in candidate worktree and original repository when checked. Parent claims therefore remain unverified.

## Reproduction

From the isolated worktree:

```sh
node docs/release-review/07-abort-fu-reader-cancel.fixture.mjs
```

Node v26.13.1 observed, exit 0, 2026-11-20. Uses synthetic `Response`-like HTTP 429, real `ReadableStream.getReader()/read()/cancel()/releaseLock()`, injected `fetchImpl` (no socket), `timeoutMs:20`, observation at approximately 65–66 ms after call start. Timing is wall-clock observational, not a strict deadline assertion; event ordering is asserted.

| Producer | Event order | Provider at ~65 ms | Outcome |
| --- | --- | --- | --- |
| Abort-aware synchronous | stream start → read begin → abort → producer error → reader released | settled | `AI endpoint failed with HTTP 429` (**wrong timeout classification**) |
| Abort-aware late error (+15 ms) | start → read begin → abort → late error → release | settled | same misclassification, no unhandled rejection observed |
| Abort-ignoring | start → read begin → abort | **unsettled** | timeout unbounded until fixture explicitly cancels reader |
| Explicit cleanup | cancel start → stream cancel → pending read settles done → lock released → cancel done | settled after cleanup | HTTP 429, demonstrates ordering |
| Direct release lock while read pending | `releaseLock()` → pending read rejects `TypeError` | settled rejection | must attach rejection handling to prevent unhandled rejection |

## Source causality

`web/analysis.mjs` approximately lines 607–651:

1. Deadline schedules only `controller.abort()`; it does **not** cancel a response-body reader.
2. Non-OK branch `await response.text()` has an inner blanket `catch { detail = ""; }` which discards `AbortError`.
3. It then throws `Error("AI endpoint failed with HTTP 429")`, bypassing outer `catch`'s `AbortError` translation.
4. On a producer that ignores abort, `response.text()` does not settle, so neither the outer `catch` nor `finally` runs. Signal abortion alone cannot guarantee a deadline.
5. Existing production path calls `response.text()` rather than `getReader()`; therefore explicit reader cancellation/release ordering is a **proposed integration seam**, not claimed current behavior.

## Suggested repair contract (not implemented)

- Retain an abort signal through body reading, and race the actual body consumption with a deadline, with a timer that remains effective after headers have arrived.
- Prefer a bounded error excerpt reader with a tracked `reader`; on timeout, first mark timeout state and initiate `reader.cancel()` without making timeout settlement depend on a producer's cancel acknowledgment. Then safely observe pending `read()` rejections and release the lock once safe.
- Handle `AbortError` explicitly before formatting HTTP errors, including if it emerges inside the non-OK branch. Preserve a genuine 429 when the body completes before the deadline.
- Avoid unhandled rejection if the losing read/cancel promise settles late. Test both abort-aware and abort-ignoring transports.
- Distinguish prompt abort timeout, HTTP 429 with finite error body, and HTTP 429 with indefinitely streaming error body in user-visible error classification.
- Consider payload byte budget and Unicode excerpt decoding separately: reader migration risks splitting UTF-8 sequences.

## Limitations

Fixture explicitly supplies the abort signal to its synthetic producer, as native fetch normally does; it does not exercise actual network sockets. Synthetic `response.text()` is implemented using a real reader, which tests Stream semantics but not a specific Node/Chromium native Response. The fixture forcibly cancels the abort-ignoring reader **after** observing the stuck state so the process can exit. Nothing here proves that all possible late unhandled rejections or cross-runtime implementations are safe. No source fix, CI, browser, deploy, push or tag occurred.
