# DG07 HTTP abort diagnostic byte-edge oracle — follow-up C

- OCP: DIALECTIC-GRID-20261121-DG07-HTTP-ABORT-BYTE-EDGE-FU-C-20261121-364C32
- Parent: DIALECTIC-GRID-DG07-UTF8-INTEGRATION-FU-B-3-20261121-20261121-A09C05
- Pinned source HEAD: 25b4265de3afcd0847f22a4fe389b73e6662857a
- Scope: host-only, test-only; no production source modification and no provider contact
- Executable: `node --test docs/release-review/dg07-http-abort-byte-edge-fu-c.test.mjs`

## Observed/proposed matrix

| Case | Proposed bounded reader: retained raw bytes | Cancel attempts | Actual pinned HEAD |
| --- | ---: | ---: | --- |
| 4095-byte body | 4095 | 0 | `response.text()` consumes entire body |
| Exactly 4096 bytes | 4096 | 1 | Consumes entire body |
| 4097 bytes | 4096 | 1 | Consumes entire body |
| Astral scalar completing at byte 4096 | 4096, valid UTF-8 | 1 | Decodes entire body |
| Astral scalar split by cap | 4096, U+FFFD replacement | 1 | Decodes entire body |
| Malformed UTF-8 at cap | 4096, replacement | 1 | Decodes entire body |
| Zero-byte chunks | Payload bytes only | 0 if EOF under cap | Consumes entire body |
| 8 MiB first chunk | 4096 copied bytes | 1 | Full 8 MiB decoded if supplied |
| Content-Length falsely 0 | 4096 from 4097 observed | 1 | Content-Length not consulted on error read |
| Caller mutates chunk afterward | Retained copy stable | 1 | No bounded copy exists |
| body getter throws | 0 | 0 | Error response.text getter/method error suppressed |
| reader.cancel rejects | 4096 | 1 attempt, 1 caught rejection | No explicit reader cancellation |
| Synthetic 2 MiB HTTP 503 | N/A | N/A | `response.text()` called once, 2,097,152 bytes delivered to text |

## Quantities and qualification

The oracle copies at most 4096 input bytes into per-chunk fragments, then concatenates them into a final 4096-byte output buffer. Thus peak *owned copied diagnostic byte payload* may approach 8192 bytes during final assembly, plus decoded JS strings and container overhead; the durable output byte array is at most 4096 bytes. It does **not** bound transient allocations made by the stream/transport, the input chunk's backing buffer, or platform decoding. An 8-MiB first chunk yields 8 MiB observed but only 4096 copied/retained in the final diagnostic.

Cancellation at exactly 4096 is an intentional early-stop policy, not evidence that a byte 4097 exists. A different policy could perform one more read to distinguish equality from overrun, at the expense of additional reading or waiting indefinitely on an open stream. The test-only reader suppresses secondary getter/read/cancel errors; it does not enforce a deadline when read or cancel never settles.

The pinned source at `web/analysis.mjs:621` performs `excerpt(await response.text(), 240)`, so truncation occurs after full-body materialization. The 2-MiB fake is deterministic and host-only. No resident-set-size claim is inferred from it.

## Verification

- `node --test docs/release-review/dg07-http-abort-byte-edge-fu-c.test.mjs`: **13 pass / 0 fail**.
- SHA256: verify with `sha256sum` after final edits.
- No production change, merge, push or deployment.

## Independent follow-up seams

1. Native ReadableStream BYOB / tee underlying allocation and cross-runtime cancellation.
2. In-flight abort versus pending `reader.cancel()` or `reader.read()`; bounded deadline and cleanup.
3. Actual HTTP error redaction after UTF-8 replacement and excerpt truncation, including asynchronous getter failures.
