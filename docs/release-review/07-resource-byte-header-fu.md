# DG07 — Resource byte/header follow-up

OCP: `DIALECTIC-GRID-07-RESOURCE-BYTE-HEADER-FU-20261121-C-20261121-7CB2C4`
Parent: `DIALECTIC-GRID-11-20261121-C92281`
Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`

## Reproduction

```sh
node tests/07-utf8-resource-oracle.mjs
node tests/07-resource-byte-header-fu.mjs
```

Observed on Node v26.13.1: **exit 0** for both. New test prints one JSON object with `limit:262144`, seven cases and detached-view observation. Values:

Observed stdout, reduced only to its deterministic outcome fields (the full JSON stdout additionally contains hashes, headers, read/pull/cancel counts and errors, all asserted or tabulated below):

```json
{"node":"v26.13.1","limit":262144,"cases":[{"name":"astral-262143","bytes":262143,"strictAccepted":true,"providerAccepted":true},{"name":"astral-262144","bytes":262144,"strictAccepted":true,"providerAccepted":true},{"name":"astral-262145","bytes":262145,"strictAccepted":false,"providerAccepted":true},{"name":"header-understated","bytes":262144,"strictAccepted":true,"providerAccepted":true},{"name":"header-overstated","bytes":262144,"strictAccepted":true,"providerAccepted":true},{"name":"replacement-over-budget","bytes":262145,"strictAccepted":false,"providerAccepted":true},{"name":"cross-realm-view","bytes":53,"strictAccepted":true,"providerAccepted":true}],"detached":{"byteLength":0,"enqueueError":null}}
```

| Case | UTF-8 bytes | SHA-256 body | Strict result | Provider |
|---|---:|---|---|---|
| astral-262143 | 262143 | 8f1b4b7702c32d46065b8f77cf5ce3bf9a2be52dfdfdd527dd94f754c6fd1e89 | accept after EOF | accept |
| astral-262144 | 262144 | 56de3a0e3db5d0a299b988078e6756e86b33251ba89bee90ef15e214fa0314d4 | accept after EOF | accept |
| astral-262145 | 262145 | 4b7d55a399f942c084238e33172d0b61473697ac817f31740f007a93c1301d21 | reject before EOF | **accept** |
| header-understated | 262144 | d1f80bf78980b121e7ca85cd364d92b8538b10709696b0c655eec00c46c3f04e | accept | accept |
| header-overstated | 262144 | d1f80bf78980b121e7ca85cd364d92b8538b10709696b0c655eec00c46c3f04e | accept | accept |
| replacement-over-budget | 262145 | b1c641591a0fa6891b6ebb1e1717b8ae7c39d3263bd17c62ea6cc9a9bfe9af8f | reject before EOF | **accept** |
| cross-realm-view | 53 | 5987c2afe8eecbce10c02802af163898a139f1ae86be4caf9b0e59add1e10c2f | accept | accept |

All observed provider `cancel` counts = 0. Provider pulled respectively 87381, 87382, 87382, 8457, 8457, 131073, 1 chunks. Strict reference read calls: 87382, 87383, 87382, 8458, 8458, 131073, 2. Chunk segmentation is 3 bytes for astral cases, 31 for header cases and 2 for replacement case. The 4-byte astral scalar is split across chunks. Decoded JSON payloads stay valid because padding is an unused top-level string and the assistant content is a valid JSON object.

Detached `Uint8Array`: byteLength 0 after transfer; synchronous enqueue error null on this Node. This is **not** evidence of safe provider parsing or zero-copy detached views.

## Interpretation

The reference meter rejects as soon as cumulative decoded chunk bytes exceed 262144; acceptance at exactly 262144 is only after `done:true`. The provider instead calls native `Response.json()` and accepts the over-limit response. `Content-Length` is advisory metadata in these constructed local responses; mismatches do not establish network framing policy.

No production source was changed, and no live provider/network request was made.

## Caveats and repair constraints

- The count measures stream-delivered byte payloads, **not** on-wire compressed bytes or memory already allocated by the producer/transport.
- The reference is an oracle, not a production implementation: its `reader.cancel()` may hang, and it does not bound empty reads, wall time, or giant single-chunk allocation.
- Native `Response.json()` buffering, CPU/memory high-water marks and browser differences remain unverified.
- The test records stream pulls and cancels; pulls do not necessarily correspond to socket reads or exact buffers retained.
- Cross-realm recognition must not rely on `instanceof Uint8Array`; detached views require explicit handling.
- Enforce byte budget while consuming body chunks before JSON decode; equality must wait for EOF; impose independent limits on read iterations, abort/cancel settlement, HTTP diagnostics, and parsed JSON structure.
- Reject or consistently treat malformed `Content-Length` independently from measured body bytes; no header can override actual metering.
