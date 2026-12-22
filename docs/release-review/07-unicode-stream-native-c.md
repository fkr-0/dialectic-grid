# DG07 — native streaming Response and parser edges

Canonical OCP: `DIALECTIC-GRID-20261121-DG07-UNICODE-STREAM-NATIVE-C-20261121-8105E1`  
Parent: `DIALECTIC-GRID-DG07-UNICODE-REENCODE-FU-20261121-20261121-225A0F`  
Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`

## Execution

```sh
node tests/07-unicode-stream-native-c.mjs
```

Observed Node **v26.13.1**, exit **0**, **9 scenarios**, **57 assertions**, no external network requests. Both native `Response.json()` and provider `fetchImpl` received independently constructed `ReadableStream` Responses with on-demand byte chunks (`highWaterMark: 0`). Watchdog: 1500 ms per invocation; provider timeout setting: 1000 ms.

## Observed matrix

| Payload | Raw bytes | Re-encoded UTF-8 | Strict raw meter | Native JSON | Provider |
|---|---:|---:|---|---|---|
| FF inside JSON string | 262143 | 262145 | accept | accept | accept |
| ED A0 80 inside JSON string | 262143 | 262149 | accept | accept | accept |
| FF inside JSON string | 262144 | 262146 | accept at EOF | accept | accept |
| ED A0 80 inside JSON string | 262144 | 262150 | accept at EOF | accept | accept |
| FF inside JSON string | 262145 | 262147 | reject | accept | accept |
| ED A0 80 inside JSON string | 262145 | 262151 | reject | accept | accept |
| FF / 262144 with delayed EOF | 262144 | 262146 | accept at EOF | accept | accept |
| Pull rejection after 23 bytes | 100 planned | 102 planned | incomplete | Error | Error |
| Invalid JSON token | 100 | 102 | raw meter accepts | SyntaxError | SyntaxError |

Each normal 26214x-byte case showed **34 enqueued chunks, 35 pulls, one EOF and zero cancel callbacks** for each native/provider stream. Delayed EOF showed identical counts. Rejected pull showed **one chunk, two pulls, zero EOF and zero cancel callbacks** on each path. Malformed JSON consumed both chunks and EOF without explicit cancellation. In particular, erroring a stream does not imply its underlying `cancel()` callback executes.

`strictMeterWouldAccept` is a reference raw-length predicate, not production behavior. The native/provider parse paths buffer to parse JSON and were observed accepting over-budget raw bytes. The 262145 case violates this reference strict-meter policy. The stream's `pull` supplies chunks on demand; it is not a socket and does not prove transport-level flow control or peak allocations.

### SHA-256 evidence

| Fixture | Raw SHA-256 | Re-encoded SHA-256 |
|---|---|---|
| FF / 262143 | `f993badff882a296f0c57b4eb342acb5450b15ab2d1735b685a3f34e6c8f25b3` | `738430337c9d0f5797c15854521639f4f72cd05f4177c9958683cfa2591276ab` |
| FF / 262144 | `72d667016fd5285fd7a67619cb60340f68a4df44369949b6830fdf0be3122600` | `a43bf2a5404639a727687012547ac017627c488e270a919902f73b960cc91a96` |
| FF / 262145 | `fb31921e60b31dee546c800f27916acb5f55c6e4bb1762902d62036c05cfd60d` | `aaeb1d234d1147a5bce434e2b0c7a3a130dde8269cc5c8bbf08edd149db56ada` |
| ED A0 80 / 262144 | `99aa76c71678b1e9981d65d4a9690efafef47730ea8feeecf2d8afd1f5e52114` | `41d1eccec29d0e7c238cee60f539da1b2455f5709573d7d4280592a16e6c5926` |
| Rejected pull | `46f28ea771da99979f01c91ac3760aebe26e0462ed5e309147834b41c62cbd2c` | `67b5ae4010dba5e5aa4f6c3887ca4a51033518c107e3a7817df25f49a8ee5fd1` |
| Invalid JSON token | `011f638b08ff599ed55ca30126414fd8a7962bce85fc7d67b8d7c17a4215a5f5` | `96080cfe5c1cc783f6a6d66fad53014dc13d0cdabe329d96efe6b6e5402d051c` |

## Caveats / UNKNOWN

- Split chunks in this fixture occur around the beginning and in repeated ~8191-byte payload slices; the invalid sequence was placed at the *end* of the JSON padding, not independently proven to straddle a chunk boundary. Explicit per-byte boundary splitting is a follow-up.
- Native `Response.json` and provider behavior are Node-specific observations, not a browser contract.
- Provider and native streams have separate instances and matching counters, but equality of counters does not prove identical memory retention.
- Source bytes are fully materialized in the fixture before consumption. Peak heap, HTTP cancellation, compression and socket shutdown are UNKNOWN.
- The delayed EOF scenario is 15 ms, safely below both deadlines. Behavior at the exact timeout boundary is UNKNOWN.
- The invalid JSON fixture has a deliberately bare ASCII padding token before the invalid byte; the observed SyntaxError proves malformed grammar rejection, not attribution to the single invalid byte.
- Actual production budget enforcement is not inferred from this provider parse path; a byte budget should explicitly count raw stream bytes prior to decoding.
