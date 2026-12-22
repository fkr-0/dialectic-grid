# DG07 native WHATWG Response byte oracle — FU-A

- Canonical OCP: `DIALECTIC-GRID-DG07-UTF8-INTEGRATION-FU-B-1-20261121-20261121-1D358D`
- Follow-up: `DG07-UTF8-FU-NATIVE-FETCH-BYTES-20261121-A`
- Parent: `DIALECTIC-GRID-11-20261121-D75CF5`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Prior independent baseline: `dg07-utf8-fu-integration-oracle.md` and companion Node test.
- Scope: dedicated fixture and this report only; no source edits, live provider, network, merges, push, deployments or hardware.

## Reproduction

```sh
node --test docs/release-review/dg07-utf8-native-fetch-bytes-fu-a.test.mjs
```

Observed Node test result: **6 tests, 6 pass, 0 fail**, exit 0, duration 114.07918 ms.

The test injects `fetchImpl` into the actual `createOpenAICompatibleProvider` and invokes `analyzeGrid`, but unlike the earlier duck-typed shim tests it supplies a *native* WHATWG `Response` backed by an actual `ReadableStream<Uint8Array>`. The endpoint is a sentinel and is never contacted. Byte metrics increment in `pull()` for each enqueued chunk; the stream's `highWaterMark: 0` limits speculative pulls. These metrics are fixture-origin raw bytes supplied to `Response`, not remote socket or HTTP-transfer measurements.

## Observations

| Case | Input / accounting | Actual result |
| --- | --- | --- |
| Invalid UTF-8 inside JSON string | Replace ASCII `?` with solitary `0xC3`; one chunk | Native `Response.json()` yields replacement U+FFFD in the semantic summary, preserving successful `hybrid-api` result |
| Split multi-byte scalar | `🧪` encoded into three chunks, boundaries inside its four-byte sequence | `Response.json()` reconstructs `A🧪B`; measured byte sum equals encoded input |
| Leading UTF-8 BOM | Three BOM bytes followed by valid JSON | Native JSON reader ignores the BOM; semantic summary is `bom`; BOM included in measured byte count |
| Malformed JSON | Truncated `{"choices":[` | Native reader consumes supplied bytes and rejects with `SyntaxError`; no local fallback |
| Large astral payload | 100,000 `🧪` scalars in a JSON envelope, encoded size greater than 400,000 bytes; two chunks | Entire response is consumed and parsed; returned semantic summary is subsequently truncated to at most 4,000 JS code units; successful `hybrid-api` |
| HTTP 503 | 300,003 bytes including malformed UTF-8 leading bytes | Native `Response.text()` consumes the entire body before the provider constructs its abbreviated error message |

## Security interpretation

- The earlier fake `json()` returning data unrelated to its stream is an artifact of duck typing and cannot serve as wire-byte evidence. These tests instead exercise actual response decoding.
- Native `Response.json()` is **not a strict UTF-8 validator**. Replacement decoding can still produce syntactically acceptable JSON. A fatal `TextDecoder` would be needed *after bounded byte reads* if rejecting invalid byte sequences is policy.
- A 4,000-code-unit semantic-output cap does **not** impose a maximum input-response byte size. The native success and error paths were observed reading every supplied byte.
- No test claims a universal browser, Node version, network stack, compressed transfer or malicious streaming resource guarantee. Fetch internals, server framing, decompression, Content-Length handling, abort races and memory peak remain **UNKNOWN**.
- There was no live provider, application-source modification, and no proof of an actual adversary remotely supplying this body.

## Candidate follow-ups (unique, independent ownership)

1. `DG07-NATIVE-FETCH-FU-STRICT-DECODER-20261121-A`: own a separate test/report pair; supply malformed UTF-8, overlong sequences, truncated terminal codepoints and BOM to a bounded fatal TextDecoder reference oracle; compare observable native JSON parsing without changing application source. Accept deterministic byte and parse tables, `node --test`, hashes.
2. `DG07-NATIVE-FETCH-FU-CANCEL-BACKPRESSURE-20261121-B`: own a separate test/report pair; native Response with pending pulls, reader cancel and abort signal races, quantify produced versus consumed bytes and settlement; avoid network and source edits. Accept finite timeouts, exact cancellation metrics, `node --test`, hashes.
3. `DG07-NATIVE-FETCH-FU-ERROR-MEMORY-20261121-C`: own a separate test/report pair; compare `Response.text()` and bounded reader on synthetic 503 bodies at several byte sizes; quantify peak memory with an explicitly bounded Node harness, label GC sensitivity and UNKNOWNs. Accept `node --test`, hashes.

These are investigation proposals, not claims of dispatched OCP tasks.
