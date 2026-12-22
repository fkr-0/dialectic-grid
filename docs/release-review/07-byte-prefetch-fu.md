# DG07 — Native Response byte prefetch follow-up

OCP: `DIALECTIC-GRID-DG07-BYTE-PREFETCH-FU-20261121-20261121-8B5747`
Parent: `DIALECTIC-GRID-07-RESOURCE-BYTE-HEADER-FU-20261121-C-20261121-7CB2C4`
Pinned reference HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`.

## Reproduction

```sh
node tests/07-byte-prefetch-fu.mjs
```

Node v26.13.1: **exit 0**, JSON stdout with `limit:262144`, 32 body-consuming cases and 2 paused-consumer cases. Each body-consuming row carries SHA-256, size, chunk-size, HWM, outcome, actual `pull`/`enqueue`/`cancel` counts, strict read count, and whether EOF was observed. The fixture hashes are:

- 262144 bytes: `d1f80bf78980b121e7ca85cd364d92b8538b10709696b0c655eec00c46c3f04e`
- 262145 bytes: `fbebde79062c733cc96cac41e0f71d6367dcf8e31e8de7cbc68a2a647a819cf7`

## Observed body-consuming matrix

For *both* highWaterMark 0 and 1:

| Bytes | Chunk bytes | Strict outcome | Strict pulls/enqueues/reads | Native JSON outcome | Native pulls/enqueues |
|---:|---:|---|---|---|---|
| 262144 | 1 | accept at EOF | 262145 / 262144 / 262145 | accept | 262145 / 262144 |
| 262144 | 8192 | accept at EOF | 33 / 32 / 33 | accept | 33 / 32 |
| 262144 | 262144 | accept at EOF | 2 / 1 / 2 | accept | 2 / 1 |
| 262144 | 262145 | accept at EOF | 2 / 1 / 2 | accept | 2 / 1 |
| 262145 | 1 | reject without EOF | 262145 / 262145 / 262145 | **accept** | 262146 / 262145 |
| 262145 | 8192 | reject without EOF | 33 / 33 / 33 | **accept** | 34 / 33 |
| 262145 | 262144 | reject without EOF | 2 / 2 / 2 | **accept** | 3 / 2 |
| 262145 | 262145 | reject without EOF | 1 / 1 / 1 | **accept** | 2 / 1 |

All strict over-budget cases invoke producer `cancel('byte-budget')` exactly once; all native `Response.json()` cases invoke zero cancels. Strict over-budget `pullsAtReject` equals `pullsAfterCancel` in these tight-consumer tests. The native extra pull is an EOF-discovery pull in this source implementation, not an extra data chunk.

## Paused consumer

A separate unbounded one-byte-per-pull source is consumed once and then intentionally left idle for one `setImmediate` turn, prior to cancellation.

| HighWaterMark | After first read | After idle turn | After cancel | Cancels |
|---:|---:|---:|---:|---:|
| 0 | 1 | 1 | 1 | 1 |
| 1 | 1 | 2 | 2 | 1 |

Thus `highWaterMark:1` permits an upstream enqueue/pull beyond what the consumer has read. A strict body meter can therefore reject after producers have already executed additional pulls in other scheduling patterns; the tight-consumer case does **not** prove the absence of speculative work.

## Interpretation and caveats

- `Response.json()` has no 262144-byte budget in this constructed Node runtime. It buffers, decodes and parses the full 262145-byte valid response.
- Pull counts are WHATWG source callback invocations, **not** socket read calls, transported bytes, retained allocations, or wire/compression accounting. The test preallocates its entire fixture, so it cannot establish a memory peak.
- A large producer chunk can exceed the limit by up to its entire chunk size before the meter inspects it. HWM is a queue strategy, not a hard upstream byte allocation bound.
- The paused-consumer experiment demonstrates HWM-dependent scheduling but is not itself a native `Response.json()` consumer. Native parsing is exercised separately at both byte thresholds.
- The strict oracle's awaited cancellation is synchronous in this fixture; stalled/rejecting cancellation is separately unresolved. Node/browser versions, actual network response streams, BYOB readers and tee/clone may differ.
- Production source unchanged; no real network or provider requests.
- For future enforcement, byte meter must wrap/consume streaming bodies before JSON decode and must account for delayed EOF, timeout, cancel settlement and producer-side prefetch separately.
