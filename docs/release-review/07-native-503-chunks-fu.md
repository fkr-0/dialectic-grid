# DG07 native HTTP 503 chunk-granularity oracle

- OCP: `DIALECTIC-GRID-DG07-NATIVE-503-CHUNKS-20261121-C-20261121-6BBFDD`
- Parent: `DIALECTIC-GRID-07-RESOURCE-NATIVE-RESPONSE-FU-20261121-A-20261121-2B21F1`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a` (verified)
- Scope: host-only `fetchImpl` returning native `Response` and `ReadableStream`; no providers, production writes, or shared-file edits.

## Reproduction

    node --expose-gc tests/07-native-503-chunks-fu.mjs

Node v26.13.1, exit 0. Stdout is a JSON object with eleven results, absolute `baseline`, `afterRead`, and `afterGC` snapshots for each provider case, and `deltaAfterRead` for RSS, heapUsed, external, arrayBuffers. No observed stderr.

## Exact findings

Fixture: 1,048,576 decoded UTF-8 bytes, beginning with `SERVICE_UNAVAILABLE ` and 300 `X` characters, followed by spaces to the exact byte total. Native HTTP status is 503. The diagnostic always equals the first 239 normalized characters followed by a Unicode ellipsis: **240 JS characters**, independently checked against the provider error. Each data source has an optional finite run of 0, 32, or 128 zero-byte chunks.

| data chunk | empty pulls | data pulls | total pulls | cancel calls | bytes enqueued | excerpt |
| ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 B | 0 / 32 / 128 | 1,048,576 | 1,048,577 / 1,048,609 / 1,048,705 | 0 | 1,048,576 | 240, parity |
| 4 KiB | 0 / 32 / 128 | 256 | 257 / 289 / 385 | 0 | 1,048,576 | 240, parity |
| 64 KiB | 0 / 32 / 128 | 16 | 17 / 49 / 145 | 0 | 1,048,576 | 240, parity |
| 64 KiB, 4 MiB tail | 128 | 64 | 193 | 0 | 4,194,304 | 240, parity |

All ten provider cases completely consumed their body before emitting the same bounded error. The finite 4 MiB adversarial whitespace tail was also read entirely. The 240-character excerpt is **not** a 240-byte read budget. The explicit-reader-cancel *control* (outside provider) consumed one 4 KiB chunk, called the source `cancel()` once, and produced `done: true`; this demonstrates the fixture can observe cancellation, but does **not** claim the provider cancels.

Memory snapshots (bytes; one execution, not deterministic benchmarks):

| case | baseline RSS | after-read RSS | delta RSS | delta heapUsed | delta external | delta arrayBuffers |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 B, no empties | 50,388,992 | 278,011,904 | +227,622,912 | +151,761,264 | +5,443,548 | +2,106,244 |
| 1 B, 128 empties | 269,709,312 | 292,450,304 | +22,740,992 | +158,381,024 | +1,048,576 | +2,097,152 |
| 4 KiB, no empties | 270,454,784 | 272,420,864 | +1,966,080 | +231,672 | +2,097,472 | +2,097,472 |
| 64 KiB, no empties | 268,484,608 | 271,433,728 | +2,949,120 | +70,136 | +2,097,472 | +2,097,472 |
| 4 MiB, 64 KiB chunks, 128 empties | 270,454,784 | 283,234,304 | +12,779,520 | +218,104 | +11,534,656 | +8,388,928 |

The 1-byte case causes large transient heap use (over 150 MiB in two measured post-read snapshots) even though the decoded body is only 1 MiB. The first case raises RSS by about 217 MiB. These are *observations*, not causal proof that every allocator or Node version behaves similarly; sequential test-order and retained RSS strongly affect deltas.

## Limits and follow-ups

- `process.memoryUsage()` records snapshots, not peak allocation or object liveness. `global.gc()` is advisory; fixtures and buffers remain referenced. Run order and allocator reuse make RSS comparisons non-independent.
- Counts refer to JS stream-source `pull()`, `cancel()`, and decoded bytes enqueued, not network reads, transport compression, or wire traffic.
- The injected `fetchImpl` does not establish live native-fetch abort propagation. This test does not simulate a permanently hung stream, non-UTF8 boundary, arbitrary malformed body, or repair implementation.
- No production byte budget, early cancellation, or body-size ceiling is proven; the pinned error path uses `response.text()` before `excerpt(..., 240)`.
- Distinct next investigations: isolate 1-byte memory peak in fresh child processes; test malformed UTF-8 chunk boundaries under native `Response.text()`; falsify timeout and cancel behavior with finite delayed chunks. These require unique ownership outside the two files allocated here.

## Dispatch governance

Before new task admission, catalog search for `503 chunks` and `resource native` returned zero matches; sibling work on clone tee, memory isolation, cancellation scheduler and HTTP-abort was observed. Fleet status reported 18 working tabs and three concurrent admitted windows. The special request to create three further prompt *files* conflicts with the explicit exclusive write ownership of only this Markdown and its test. No prompt files or OCP tasks were created by this worker; three executable follow-up briefs are supplied in the final checkpoint for operator-scoped admission. This is an unsatisfied campaign requirement, not a dispatch receipt.
