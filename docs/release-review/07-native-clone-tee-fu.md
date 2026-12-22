# DG07 native Response clone/tee retention oracle

OCP: `DIALECTIC-GRID-DG07-NATIVE-CLONE-TEE-20261121-B-20261121-4E8268`
Follow-up: `DG07-NATIVE-CLONE-TEE-20261121-B`
Parent: `DIALECTIC-GRID-07-RESOURCE-NATIVE-RESPONSE-FU-20261121-A-20261121-2B21F1`
Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`

## Execution

Read `docs/release-review/07-resource-native-response-fu.md` and `tests/07-resource-native-response-fu.mjs` before creating this self-contained oracle. Host-only injected `fetchImpl`; native Node `Response`, `Response.clone()`, and 64 KiB pull-driven `ReadableStream`. No real network calls, browser fetch, provider credentials, production changes, or shared-file edits.

Exact command: `node --expose-gc tests/07-native-clone-tee-fu.mjs`
Node: `v26.13.1`; observed exit: **0**. The stdout is one indented JSON object with `node`, `gcExposed: true`, `note`, and eight `cases`. Every case includes the four *absolute* process-memory snapshots (`before`, `afterClone`, `afterProvider`, `afterGC`) and `deltaAfterProvider`. Selected exact stdout values are tabulated below (bytes).

| Status | Size | Clone? | Produced | Pulls | Cancels | Cancellation | Δ RSS | Δ heapUsed | Δ external | Δ arrayBuffers |
| --- | ---: | :---: | ---: | ---: | ---: | --- | ---: | ---: | ---: | ---: |
| 200 | 1 MiB | no | 1048576 | 17 | 0 | not-applicable | 14831616 | 3241192 | 5246197 | 2106244 |
| 200 | 1 MiB | yes | 1048576 | 17 | 0 | resolved | 3112960 | 126696 | 4194251 | 3145728 |
| 503 | 1 MiB | no | 1048576 | 17 | 0 | not-applicable | 1966080 | 56040 | 3145728 | 2097152 |
| 503 | 1 MiB | yes | 1048576 | 17 | 0 | resolved | 2293760 | 90752 | 4194293 | 3145728 |
| 200 | 16 MiB | no | 16777216 | 257 | 0 | not-applicable | 48168960 | -412208 | 50331648 | 33554432 |
| 200 | 16 MiB | yes | 16777216 | 257 | 0 | resolved | 50626560 | 308944 | 67108811 | 50331648 |
| 503 | 16 MiB | no | 16777216 | 257 | 0 | not-applicable | 29163520 | 190816 | 50331648 | 33554432 |
| 503 | 16 MiB | yes | 16777216 | 257 | 0 | resolved | 44072960 | 210592 | 67108853 | 50331648 |

HTTP 200 yields `{ "ok": true }`; HTTP 503 yields `AI endpoint failed with HTTP 503: unavailable` (the latter remains fully read before diagnostic truncation). Every producer closes after exactly 1 MiB or 16 MiB, and every consumer settles within a 15-second test deadline. On each clone, the unread branch is explicitly canceled after the provider finishes; its cancel promise settled within 100 ms. The underlying source's `cancel()` was never called: the other tee branch had reached EOF.

## Findings and limits

- Native Node clone tee causes extra queued retention while the second branch is not consumed. In 16 MiB cases, `arrayBuffers` measured about 48 MiB at the post-provider snapshot with clone versus 32 MiB without (additional 16 MiB). HTTP 200 and 503 agree at this granularity.
- This is a *measurement*, not a proof of permanently reachable retention or a universal ceiling. GC/allocator, process history, stale references and scheduling affect RSS and external memory. The post-GC clone cases still have nonzero arrayBuffers (e.g. 27,803,304 for 200 16 MiB), but there is no reachability analysis.
- The tee's source pull count was unchanged by cloning, and the source had no intrinsic byte budget. The source is finite; it cannot falsify indefinite/unbounded producers, delayed pulling or stalled branch cleanup.
- A 64 KiB source chunk includes the first bytes of a valid success envelope or 503 error, followed by spaces. The successful parser accepts padded JSON. The diagnostic on 503 remains truncated in the error message despite complete consumption.
- The injected stream is an application-level source, not real browser/fetch transport, compression, network wire bytes or HTTP backpressure. `Response.clone()` is created in the fixture, not by the provider's own code. No browser behavioral equivalence is asserted.

## Independent follow-up prompts (not dispatched by this oracle)

Each is independent, has distinct ownership, and must preserve host-only/no-live-provider/no-production-edit scope. Dispatch only after catalog, sibling ownership and physical fleet review.

1. **DG07-NATIVE-TEE-SLOW-DRAIN-C-20261121**: Own only `tests/07-native-tee-slow-drain-fu.mjs` and `docs/release-review/07-native-tee-slow-drain-fu.md`. Falsify queued retention when the clone reads one 64 KiB chunk then pauses, versus never reads and promptly cancels, under 1/16 MiB 200/503. Require bounded deadlines, source pull/cancel counts, process memory snapshots, stdout/exit/hash. No other edits.
2. **DG07-NATIVE-TEE-ABORT-D-20261121**: Own only `tests/07-native-tee-abort-fu.mjs` and `docs/release-review/07-native-tee-abort-fu.md`. With injected native Response streams, independently probe provider abort just before/after first pull while clone is unread; prove whether timeout and listener cleanup settle, guard every async operation with bounded deadlines; document distinguishable source vs fetch-layer cancellation. No other edits.
3. **DG07-NATIVE-TEE-ISOLATED-RSS-E-20261121**: Own only `tests/07-native-tee-isolated-rss-fu.mjs` and `docs/release-review/07-native-tee-isolated-rss-fu.md`. Run 1/16 MiB 200/503 clone/nonclone scenarios each in independent Node subprocess; compare peak RSS/arrayBuffers sampling and post-cleanup values, process exits 0, reproducible command/log/hash. No other edits.

The three tasks above require the exact mandatory recursive delegation contract and special campaign rule from the parent prompt in every dispatched child. They are proposals, not receipts.
