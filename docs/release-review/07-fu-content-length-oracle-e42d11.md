# DG07 Content-Length policy oracle — E42D11-B

- Durable OCP: `DIALECTIC-GRID-DG07-CONTENT-LENGTH-POLICY-ORACLE-E42D11-20261121-C4CBA5`
- Unique follow-up: `DIALECTIC-GRID-DG07-CONTENT-LENGTH-FU-E42D11-B`
- Parent: `DIALECTIC-GRID-20261121-DG07-STREAM-HTTP-PARITY-09ECB3-20261121-E42D11`
- Immutable baseline: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Scope: isolated test + report, no application edits, no remote provider.

## Reproduction

```sh
node --test docs/release-review/07-fu-content-length-oracle-e42d11.test.mjs
```

17 assertions/tests pass (17 passed, 0 failed). All responses are injected; `example.invalid` is a constructor-only endpoint and fetch never reaches the network.

## Observed baseline

`web/analysis.mjs:590-652` creates and calls the provider. At lines 629-637, non-OK HTTP is rejected and a bounded excerpt of response text enters the thrown error. At lines 638-642, an OK response is read through `response.text()`, falling back to `JSON.stringify(await response.json())` when text is absent. The completed *string's UTF-16 length* is tested against 256 KiB; neither `response.headers`, `Content-Length`, incremental stream bytes, nor transport-length reconciliation is inspected. At 583-588, assistant content is similarly bounded by JS string length. Consequently this is neither a wire-byte cap nor a length mismatch policy. It may allocate oversized bodies before checking.

## Oracle matrix

| Header | Strict parser | Baseline injected OK response | Reject mismatch | Advisory |
| --- | --- | --- | --- | --- |
| absent | unknown | accepted | accepted | accepted |
| `false` | invalid | accepted | accepted | accepted |
| `1.5` | invalid | accepted | accepted | accepted |
| `+1`, `-1` | invalid | accepted | accepted | accepted |
| `1e1000` | invalid | accepted | accepted | accepted |
| `0001` | invalid | accepted | accepted | accepted |
| actual minus one | valid, undersized | accepted | rejected | accepted |
| actual plus one | valid, oversized | accepted | rejected | accepted |
| exact wire UTF-8 bytes | valid, equal | accepted | accepted | accepted |
| `9007199254740993`, 500 digit decimal | unsupported huge | accepted | accepted | accepted |

Policy labels in the last columns are **reference expectations**, not production behavior. A proposed bounded parser uses an anchored decimal grammar and `BigInt`, rejecting out-of-range values without floating-point coercion. The reference strict policy treats absent/invalid/unrepresentable headers as unknown and rejects only a *valid* known mismatch. A more restrictive invalid-header rejection is a separate design decision. Advisory means never rejecting solely for header/body mismatch, while still enforcing the independent streaming byte cap.

A supplemental astral Unicode/Chinese fixture establishes `Buffer.byteLength(raw, "utf8") > raw.length`: using `raw.length` in a byte comparison is unsound. JSON-only compatibility ignores the header as well. The HTTP 503 fixture rejects before successful-body handling; the test harness supplies a short fake error body. Oversized response rejection occurs **after** a single `text()` resolves. No real HTTP framing, content encoding, decompression, duplicated headers, reader cancellation, or browser normalization is proven by these injected objects.

## Sanitized errors and local fallback

Provider-level HTTP errors can currently contain an excerpt from the remote body (`web/analysis.mjs:629-636`); use only synthetic error strings in this oracle. The outer analysis catch at `web/analysis.mjs:527-534` replaces provider failures with a generic `Remote analysis unavailable; local results preserved (...)` and sets `report.engine.mode = "local"`. These are source observations; the present tests directly exercise provider construction and parsing, not a full grid fallback assertion.

## Recommendation and unresolved questions

Recommend an explicit **advisory** Content-Length policy for streaming responses because intermediaries/transparent decompression and fake transports may make header lengths unsuitable for semantic body-byte equality. Enforce an independent ceiling over actual received `Uint8Array.byteLength` with overflow-safe accumulation (`if chunkBytes > cap - total` before addition), and count the raw consumed stream bytes as exposed by the transport. Never let an advertised length bypass byte accounting. If strict mismatch is chosen, define interpretation of absent/invalid, compressed bodies, chunked transfer, and JSON-only adapters, and expose a sanitized, bounded mismatch error. No production modification was authorized.

The parent parity report `docs/release-review/07-fu-stream-http-parity.md` is **absent in this pinned isolated checkout**; parent claims could not be cross-validated. Follow-ups should separately address real streaming transport semantics, malformed/multiple header policy and fallback integration without competing source edits.
