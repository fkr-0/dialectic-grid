# DG07 detached typed-array consumption oracle

- OCP: `DIALECTIC-GRID-DG07-DETACHED-CONSUME-FU-20261121-20261121-1DA030`
- Parent: `DIALECTIC-GRID-07-RESOURCE-BYTE-HEADER-FU-20261121-C-20261121-7CB2C4`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Runtime: **Node v26.13.1**, host-only; no network or production edit.

## Command and observed result

`node tests/07-detached-consume-fu.mjs` exited **0**, emitting a single JSON object with `node`, `timeoutMs:800`, `payloadSha256`, and twelve `observations`; no stderr. Payload SHA-256:
`4062edaf750fb8074e7e83e0c9028c94e32468a8b6f1614774328ef045150f93`.

| Input | Synchronous enqueue | Response.text() | Response.json() |
|---|---|---|---|
| Native Uint8Array | accepted | fulfilled | fulfilled |
| vm cross-realm Uint8Array | accepted | fulfilled | fulfilled |
| detached before enqueue | accepted | TypeError: Cannot perform %TypedArray%.prototype.set on a detached or out-of-bounds ArrayBuffer | same |
| detached in queued microtask after enqueue | accepted | same TypeError | same |
| vm cross-realm DataView | accepted | TypeError: Received non-Uint8Array chunk | same |
| Proxy of Uint8Array spoofing byteLength=999999 | accepted | TypeError: Received non-Uint8Array chunk | same |

Every run had `pulls:1, reads:1, cancels:0`, with no timeout. Successful text and JSON settlement had `valueLength:11`, `valueSha256` equal to the payload hash. All failed settlements had null value hash and length. The stream accepts arbitrary queued values, but the native Response consumer validates or copies them later. The late detach probe queues a transfer microtask, so it establishes this particular scheduling interleaving, not all races.

## Implications and limits

- The earlier synchronous detached `enqueueError:null` is not evidence of successfully parsed data. Both native consumers reject at actual consumption.
- Cross-realm Uint8Array is accepted, despite failing `instanceof Uint8Array` in the caller realm. Cross-realm DataView is a BufferSource but is not accepted as a byte stream chunk.
- The Proxy's own `byteLength` reports 999999, yet Response rejects its brand rather than trusting that number. This does **not** test arbitrary malicious getters inside a custom strict meter.
- Pull/read counters are logical Web Stream operations, not network reads. `cancel:0` after rejected consume is an observation, not a resource-cleanup guarantee. The test has an 800ms promise settlement deadline; it is not an independent OS process watchdog.
- No claim is made about browser runtimes, native network fetch, compressed wire bytes, allocator peaks, or every possible detachment interleaving.

## Repair constraints

Meter actual consumed bytes before decoding; reject detached and non-byte chunks explicitly, including cross-realm semantics via robust intrinsic/brand checks. Do not infer safe byte content merely from successful enqueue or untrusted property getters. Add a bounded process-isolated rejection/cleanup oracle before treating native Response failures as fully resource-safe.
