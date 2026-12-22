# DG07 native Fetch UTF-8 partial body oracle (B)

- Canonical task: `DIALECTIC-GRID-DG07-NATIVE-FETCH-UTF8-PARTIAL-20261121-20261121-0CB763`
- Unique follow-up: `DG07-NATIVE-FETCH-UTF8-PARTIAL-20261121-B`
- Parent: `DIALECTIC-GRID-20261121-DG07-HTTP-ABORT-NATIVE-FETCH-ABORT-FU-C-20261121-88127A`
- Pinned production HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: this report and `dg07-native-fetch-utf8-partial-b.test.mjs` only for test implementation; no production edits, external provider, push or deployment.
- Command: `node --test docs/release-review/dg07-native-fetch-utf8-partial-b.test.mjs`
- Node: v26.13.1 (same host as parent).
- Parent evidence: `dg07-http-abort-native-fetch-fu-a.md`, `dg07-http-abort-native-fetch-fu-a.test.mjs`.

## Method

Each fixture serves two distinct POST requests to a loopback `127.0.0.1` HTTP 503 response: first from the real `createOpenAICompatibleProvider` using the default native `globalThis.fetch`, then from a direct independent native `fetch` body reader. The control reader consumes Uint8Array chunks using `ReadableStreamDefaultReader.read()` and incremental `TextDecoder('utf-8')`; it counts **consumed bytes** before decoding. The server independently counts byte lengths passed to `ServerResponse.write` and observes `ServerResponse.close` events. A response's `close` event establishes response transport completion/closure but is not a packet-level receipt; server-emitted bytes are not independently proven to have arrived at the provider. Provider body consumption and its `bodyUsed` value are not exposed by the production API.

Fixtures use exact hex bytes, 12 ms inter-chunk spacing, an explicit 75 ms provider deadline for held bodies, 500 ms otherwise, a 1500 ms watchdog, and an elapsed-time bound below 1000 ms. Control held-body reads abort **after consuming the first stream chunk**, in contrast to the provider's timer-controlled abort. Accordingly control elapsed milliseconds are relative to its first read, not directly comparable to the provider's full request time. This is an observation of two abort policies, not a proof of identical scheduling.

## Observed results

| Fixture | Server bytes per request | Control bytes consumed | Control decoded text | Control read terminal | Provider error | Provider ms | Close |
|---|---:|---:|---|---|---|---:|---|
| Split valid euro (`41 e2` / `82` / `ac 42`) | 5 | 5 | `A€B` | EOF | `HTTP 503: A€B` | 49.1 | Both closed |
| Incomplete at EOF (`41 e2 82`) | 3 | 3 | `A�` | EOF | `HTTP 503: A�` | 17.1 | Both closed |
| Malformed (`41 e2 28` / `a1 42`) | 5 | 5 | `A�(�B` | EOF | `HTTP 503: A�(�B` | 26.0 | Both closed |
| Hold after incomplete (`41 e2`) | 2 | 2 | `A` before decoder flush | AbortError | `HTTP 503` (no detail) | 76.0 | Both closed |
| Hold after complete (`41 e2 82 ac`) | 4 | 4 | `A€` before decoder flush | AbortError | `HTTP 503` (no detail) | 74.2 | Both closed |
| Destroy after lead (`41 e2`) | 2 | 2 | `A` before decoder flush | TypeError | `HTTP 503` (no detail) | 15.9 | Both closed |

For the error column, each `HTTP 503` is prefixed by `AI endpoint failed with `. The output is a single host run; times are illustrative and bounded via assertions, not guaranteed exact durations.

## Interpretation and limitations

1. Native Fetch + `TextDecoder` yields the same replacement sequence that the provider's `response.text()` exposed for *completed* malformed or truncated HTTP 503 bodies. A truncated multi-byte sequence at a **clean EOF** is not a thrown parser error: it yields U+FFFD.
2. When a pending native 503 body is aborted or the socket fails before EOF, the provider catches the body-read rejection and returns only `AI endpoint failed with HTTP 503`, without even already complete UTF-8 prefix text. This is diagnostic redaction, not proof of zero bytes received.
3. The control reader counted 2, 3, 4, or 5 bytes depending on the fixture; the provider's exact received-byte count remains **UNKNOWN**. Server-side emitted byte totals match intended fixture sizes for both independent requests.
4. `response.close` was observed in all 12 requests, but normal completed response closure does not imply the TCP socket closed. It cannot establish whether Undici reused a keep-alive socket, and no socket-per-request claim is made.
5. The reader intentionally does not flush its incremental TextDecoder on abort/destroy. A fabricated replacement character after abrupt termination would not represent a clean end-of-stream. The native `response.text()` also rejects on those paths, losing its partial decoded prefix.
6. Node v26.13.1 only. No browser Fetch, cross-version Undici, TCP acknowledgement or provider-internal stream-instrumentation conclusions.

## Verification

```text
node --test docs/release-review/dg07-native-fetch-utf8-partial-b.test.mjs
tests 6; pass 6; fail 0; cancelled 0; skipped 0; duration_ms 679.367394
```

## Follow-up seams

Three independent bounded operator follow-ups are required and tracked separately: (1) cross-version UTF-8 decoding parity and malformed-sequence taxonomy; (2) chunk segmentation and byte-consumption races at timeout thresholds; (3) socket lifetime and TCP-level close-versus-reuse semantics. Each should own its own new test/report pair and preserve this test, parent evidence and production source unchanged. All three prompts were submitted through canonical `chatgpt-ops run` and assigned distinct OCP task IDs, but **delivery failed closed** because ABC found no safely recyclable inactive targets in full fleet windows. No manual browser replacement or alternate transport was attempted. The three executable prompt files remain in `agent-prompts/`. See dispatch receipts below.
## Canonical operator attempt receipts

| Follow-up | Created OCP task | Dispatch |
|---|---|---|
| Node version parity | `DIALECTIC-GRID-DG07-NATIVE-FETCH-UTF8-PARTIAL-B-UTF8-VERSION-PA-20261121-D7E5FC` | Fail-closed, fleet chatgpt/1 window 774438108: 1 removal required, 0 safe inactive targets |
| Chunk boundary races | `DIALECTIC-GRID-DG07-NATIVE-FETCH-UTF8-PARTIAL-B-UTF8-CHUNK-BOUN-20261121-1490DC` | Fail-closed, fleet chatgpt/0 window 774437957: 1 removal required, 0 safe inactive targets |
| Socket lifecycle | `DIALECTIC-GRID-DG07-NATIVE-FETCH-UTF8-PARTIAL-B-UTF8-SOCKET-LIF-20261121-D91B34` | Fail-closed, fleet chatgpt/0 window 774437957: 1 removal required, 0 safe inactive targets |

Preserve queued identities; a later fleet operator should inspect state, reclaim only proven disposable resources under the supported policy, then explicitly retry existing tasks. Do not create duplicate OCP identities.

