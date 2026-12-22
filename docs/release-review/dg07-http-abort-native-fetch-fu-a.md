# DG07 native Node Fetch abort after HTTP 503

- Canonical task: `DIALECTIC-GRID-20261121-DG07-HTTP-ABORT-NATIVE-FETCH-ABORT-FU-C-20261121-88127A`
- Unique follow-up: `DG07-HTTP-ABORT-NATIVE-FETCH-20261121-A`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Host: Node.js v26.13.1; no external provider, no production source changes.
- Files: `docs/release-review/dg07-http-abort-native-fetch-fu-a.test.mjs` and this report.
- Invocation: `node --test docs/release-review/dg07-http-abort-native-fetch-fu-a.test.mjs`

## Experiment

Actual `globalThis.fetch`, not a fabricated Response, makes a POST to a loopback-only `127.0.0.1` HTTP server. The provider is `createOpenAICompatibleProvider` imported directly from `web/analysis.mjs`. Its timer aborts the shared fetch signal while the provider awaits headers or `response.text()`. The independent control client calls Node `fetch` with the same signal pattern and observes `response.bodyUsed`.

Socket close is observed on the server's `ServerResponse.close` for requests with headers, or `IncomingMessage.close` before headers. Those events show transport closure, **not** necessarily one socket per request, nor transport-level byte reception acknowledgments. Body byte counts for provider fixtures are bytes written to the server response; the provider doesn't expose a Response object, so its `bodyUsed` is **not observable**. Control-client bytes are counted from consumed text. No assertion extrapolates emitted bytes to bytes received.

## Node v26.13.1 measured results

| Scenario | Provider or control result | Settlement ms | Bytes | Socket close |
|---|---|---:|---:|---|
| Abort before headers, 65 ms deadline | `AI endpoint timed out` | 63.4 | 0 emitted | yes |
| 503 headers, stalled body, 65 ms | `AI endpoint failed with HTTP 503` | 65.0 | 0 emitted | yes |
| 503 + stalled partial body, 65 ms | `AI endpoint failed with HTTP 503` | 64.9 | 8 emitted | yes |
| 503 + completed chunked detail | `HTTP 503: detail-a detail-b` | 20.4 | 17 emitted | completion |
| 503 + socket destroyed mid-body | `AI endpoint failed with HTTP 503` | 18.9 | 4 emitted | abrupt |
| Control 503 + signal abort while `text()` awaits | `AbortError`, `bodyUsed=true` | 15.7 | 5 emitted | yes |
| Control 503 + completed chunks | `firstsecond`, `bodyUsed=true` | 15.8 | 11 received | completion |

Numbers are one run's measurements, not guaranteed timing bounds; assertions require settlement within 1000 ms and use a 1500 ms watchdog. The suite is deterministic in state transitions and bounded in time, but timing jitter and socket reuse may influence wall-clock numbers. The delayed provider success fixture's body totals 17 ASCII bytes.

## Interpretation

1. Prior to headers, native Node `fetch()` rejects on abort, and the provider translates its `AbortError` into `AI endpoint timed out`.
2. After a non-2xx 503 header, `response.text()` rejects when the transport's abort signal fires. The provider's inner diagnostic catch deliberately suppresses the rejection, then raises `AI endpoint failed with HTTP 503`. This **does not mean the read ignored the deadline**.
3. On abrupt socket failure during the diagnostic body, the provider likewise keeps the HTTP status; it does not disclose partial text.
4. The independent control confirms the native body consumption begins with `bodyUsed=false`, flips to `true` when read begins, and that aborting an active read rejects `AbortError` and closes the response transport without an explicit application `response.body.cancel()`. The test cannot distinguish internal undici stream cancellation from socket teardown.
5. These observations apply only to Node v26.13.1 on the tested host. They are **not** evidence for browser Fetch, browser service-worker behavior, other undici versions, or artificial/injected Responses. A hung custom `text()` can still ignore the signal, as shown by the sibling `dg07-utf8-http-abort-fu-c.test.mjs`.

## Reproduction output

```text
MEASURE preheaders {"elapsedMs":63.40875100000001,"bytes":0,"closed":true}
MEASURE header-only {"elapsedMs":65.036527,"bytes":0,"closed":true}
MEASURE partial {"elapsedMs":64.88765699999999,"bytesWritten":8,"closed":true}
MEASURE complete {"elapsedMs":20.36682400000001,"bytes":17}
MEASURE abrupt {"elapsedMs":18.944642999999985,"bytesWritten":4}
MEASURE control-abort {"elapsedMs":15.71519699999999,"bytesWritten":5,"bodyUsed":true,"closed":true}
MEASURE control-complete {"elapsedMs":15.819343000000003,"bytesRead":11,"bodyUsed":true}
tests 7, pass 7, fail 0, cancelled 0, skipped 0
```

## Outstanding independent verification

- Node 20/22/24 cross-version native fetch behavior and event ordering.
- Partial UTF-8 sequence before abort: exact diagnostic redaction and how many bytes the reader consumes.
- Transport keep-alive and control `response.body.cancel()` versus abort, including socket reuse and undici error variants.

Each is a separately ownable verification follow-up. No merges, pushes, deployments or provider calls were made.
