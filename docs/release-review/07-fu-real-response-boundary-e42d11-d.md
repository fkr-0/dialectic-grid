# DG07 — Offline native Response UTF-8 boundary oracle (E42D11-D)

- OCP: `DIALECTIC-GRID-20261121-DG07-ADAPTER-REALRESPONSE-E42D11-D-20261121-2C1186`
- Child identity: `DG07-ADAPTER-FU-DG07_ADAPTER_REALRESPONSE_E42D11_D-20261121`
- Parent: `DIALECTIC-GRID-DG07-STREAM-ADAPTER-INTEGRATION-ORACLE-E42D11-20261121-455BFE`
- Pinned detached HEAD: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Scope: this document and the matching `.test.mjs` only; no production edits, provider calls, push, merge, or deployment.

## Reproduction

```sh
node --test docs/release-review/07-fu-real-response-boundary-e42d11-d.test.mjs
sha256sum docs/release-review/07-fu-real-response-boundary-e42d11-d.*
```

The six tests use Node's native `Response`, `ReadableStream`, and `TextEncoder` with injected `fetchImpl`, invoking `createOpenAICompatibleProvider` via actual `analyzeGrid`. The endpoint is a non-contacted `example.invalid` string; no live fetch occurs.

| Fixture | Observed assertion | Interpretation |
| --- | --- | --- |
| Four-byte astral codepoint split at three individual byte boundaries | hybrid-api, exact summary, 4 pull reads | Native `Response.text()` decodes UTF-8 across chunks. |
| Invalid 0xff inside JSON string | hybrid-api with U+FFFD replacement | Native decoding is lossy for malformed bytes; no raw-byte identity survives. |
| 70,000 astral codepoints | hybrid-api despite UTF-8 byte length above 262,144; accepted summary subsequently cut to 4,000 UTF-16 units | `raw.length` is UTF-16 code units, not transport bytes. |
| ASCII payload over limit | local fallback, stream fully consumed | Check occurs after native `text()` has buffered/decoded the entire body. |
| Native response versus synthetic `{ok, status, body}` without `text/json` | native hybrid-api; synthetic local fallback | A stream-only test double is not a faithful native `Response` adapter under this implementation. |
| Native HTTP 503 body containing diagnostic | local fallback with generic error, no diagnostic leakage | Error reporting is redacted; `response.text()` still consumes diagnostic body without a byte cap. |

## Source anchors

- `web/analysis.mjs:8`: constant `MAX_PROVIDER_RESPONSE_BYTES = 256 * 1024`.
- `web/analysis.mjs:583-586`: inner assistant content checked by JavaScript string length.
- `web/analysis.mjs:632`: non-OK HTTP diagnostic read with `response.text()`.
- `web/analysis.mjs:639-642`: successful response read in full, then `raw.length` check and JSON parse.
- `web/analysis.mjs:450-477`: sanitized provider arrays; accepted summary is separately limited to 4,000 code units.

## Finding and claim boundaries

**Confirmed at this pinned baseline:** the 256 KiB gate is a post-decode UTF-16 string-length cap, not an inclusive raw-byte cap or pre-allocation streaming bound. A native response whose UTF-8 wire representation exceeds 256 KiB can be accepted when its decoded JavaScript string has fewer than 262,145 code units. Malformed bytes are replacement-decoded. Content is advisory; the grid remains unchanged and fallback retains the local report.

**Not established:** absolute peak heap use, node/browser streaming parity across versions, actual network wire bytes (compression/content-encoding and transfer framing), content-length policy, prompt-body exfiltration behavior, or timeout/cancel settlement. These offline fixtures prove only bytes enqueued into an in-memory native `ReadableStream`, not live transport promises.

Parent `07-fu-adapter-integration-e42d11.md` and its matching test were not present in the pinned tree at inspection time, so their specific assertions could not be compared directly. The synthetic distinction above is observed independently.

## Narrow follow-ups

1. Independently test native `Response` byte accounting under content-encoding and advisory Content-Length; clarify decoded-body versus transfer-byte metric without a live endpoint.
2. Falsify native `Response.text()` abort and cancel races, including unresolved pull and cancellation rejection; count listener attach/remove and settlement.
3. Verify integration policy of successful and non-OK responses at precise 262,144/262,145 UTF-8 byte boundaries and redacted diagnostics; propose a bounded stream-reader change only, without editing source in this oracle.

Each should own a distinct documentation/test pair in a separate pinned worktree and report test count, hash, and residual uncertainty.
