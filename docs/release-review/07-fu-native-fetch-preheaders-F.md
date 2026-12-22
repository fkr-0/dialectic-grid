# DG07 native fetch preheader abort and disconnect oracle F

- OCP: `DIALECTIC-GRID-DG07-NATIVE-FETCH-PREHEADER-ABORT-F-20261121-20261121-10ECAE`
- Follow-up: `DG07-NATIVE-FETCH-PREHEADER-ABORT-F-20261121`
- Parent: `DIALECTIC-GRID-20261121-DG07-LISTENER-NATIVE-FETCH-CLEANUP-D-20261121-E2EFB6`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Runtime observed: Node v26.13.1; real native fetch; 127.0.0.1 ephemeral HTTP server only.
- Test: `node --test docs/release-review/07-fu-native-fetch-preheaders-F.test.mjs`
- Result: **3 pass, 0 fail, 0 skipped**; production source unchanged.

## Independent observations

| Case | Native fetch outcome | Signal | Time to settle | HTTP request / socket closes | Listener wrapper (add/remove/active) |
| --- | --- | --- | --- | --- | --- |
| Server writes no status/headers; provider 90 ms timer | AbortError, translated to `AI endpoint timed out` | aborted, one observed abort event | 94 ms | 1 / 1 | 2 / 1 / 1 |
| Server destroys accepted socket before HTTP status | TypeError `fetch failed` | not aborted, zero abort events | 23 ms | 1 / 1 | 2 / 1 / 1 |
| Direct client AbortController, no status/headers | AbortError | aborted, one abort event | 82 ms | 1 / 1 | 2 / 1 / 1 |

All cases assert eventual one `request-close` and one `socket-close`, independently from fetch settlement and signal state; connection tracking is cleaned in `finally` with `closeAllConnections`, socket destruction and awaited `server.close`. Bound checks are generous (under 2 seconds for local abort, under 1.2 seconds for disconnect). Direct client abort is a **native transport control** case, not a claim that the provider exposes a public cancel method.

## Interpretation

- The provider's timer is cleared after settlement, but its signal is already aborted in the silent-server case. A server-initiated disconnect rejects the fetch without aborting the signal. These are measurably distinct failure mechanisms.
- The observed `add/remove/active` counters intercept only per-instance `signal.addEventListener` calls. They are **not authoritative leak counts**. Their active set includes the oracle's own once listener, whose removal need not be observed by the monkeypatch. Native once/weak or internal transport listeners, GC and socket pooling may behave differently across Node versions.
- `IncomingMessage` `close` means the request lifecycle ended; it is not itself proof of peer disconnect. Socket `close` is recorded separately. We did not infer HTTP response headers from request arrival.
- The no-header and disconnect paths call `createOpenAICompatibleProvider`; the third path tests native fetch directly because the provider does not expose its internal AbortController.
- No live provider, network beyond loopback, source edits, hardware or secrets.

## Follow-up falsification seams

1. Verify request-vs-socket event ordering with delayed request-body streams and abrupt half-close.
2. Measure listener cleanup after microtasks/GC with independent EventTarget instrumentation, without treating wrapper state as a leak oracle.
3. Vary preheader cancellation at the boundary of TCP accept, request admission and response status write, including reproducible race schedules.
