# DG07 — HTTP diagnostics/header compatibility at the streaming seam

- Task: `DIALECTIC-GRID-20261121-DG07-STREAM-HTTP-PARITY-09ECB3-20261121-E42D11`
- Parent: `DIALECTIC-GRID-20261120-DG07-JSON-STREAM-SEAM-20261120-09ECB3`
- Pinned HEAD: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Offline proof: `node --test docs/release-review/07-fu-stream-http-parity.test.mjs`
- Related upstream seam: `01eca80:docs/release-review/07-fu-json-stream-seam.md` and its Node fixture (not present at pinned HEAD). The original checkout contains other untracked release-review files; neither was modified.

## Source-level seam

`web/analysis.mjs:607-649` uses a timeout AbortController for fetch, but successful responses are loaded eagerly through `text()`, or a JSON-only mock via `JSON.stringify(await json())`. Only after reading does it check `raw.length > 262144` (UTF-16 units). The `body.getReader()` stream is not consumed; `Content-Length` is never checked. For non-OK HTTP, `await response.text()` is unbounded before `excerpt(...,240)`. If `text()` is absent, that call fails inside a swallowed catch, leaving a generic HTTP status. An unresponsive text read can outlive AbortController expiry.

`analyzeGrid` catches provider failures into a sanitized `providerError` and preserves the local report and grid cells. The response bytes are never exposed directly in this error report. The provider's thrown error may nevertheless contain up to 240 characters of server-supplied diagnostic text before sanitization: do not treat it as safe for logs.

## Baseline parity matrix

| Status/body | text()-only (or text + body) | json()-only | stream-only |
| --- | --- | --- | --- |
| 200 valid envelope | Hybrid advisory | Hybrid advisory via reserialization | Local fallback: missing `json` after missing `text` |
| 400 / 503 | Local; fully reads body before truncating detail | Local; missing `text()` yields generic HTTP status | Local; generic HTTP status, stream unread |
| 200 empty body | Local, JSON parse error | Local, JSON parse error | Local, transport method failure |
| 200 malformed JSON | Local | Local | Local |
| 200 invalid UTF-8 | Decodes with replacement, then JSON may fail or mutate strings | Depends on injected `json()` decoder | Local without reading bytes |
| Missing / `false` / understated / overstated Content-Length | Ignored | Ignored | Ignored |

The fixture asserts all three transport families for 200/400/503, advisory fallback, bounded sanitized report text, and header variants. It asserts the generic fallback and absence of HTTP status or response detail in public `providerError`: errors are normalized at the report boundary.

### Limits and security implications

- A false low `Content-Length` does not constrain actual response allocation, including 400/503 diagnostic paths. A false high value does not reject a valid payload.
- `raw.length` measures UTF-16 code units, so valid UTF-8 wire bytes may exceed the nominal 256-KiB budget while passing; the json-only adapter measures reserialized representation, not original bytes.
- Stream-only standard-like mocks are currently incompatible in both OK and non-OK paths. The report's successful local fallback is not proof of a bounded wire reader.
- An invalid UTF-8 byte sequence may be replacement-decoded by `text()`; a fatal decoder is needed to reject it consistently.
- HTTP 400/503 body contents should be bounded or omitted before any decoding or diagnostic excerpt; sanitize both externally reported and internal logged errors.
- This fixture is deterministic and offline. It establishes pinned-baseline behavior, not a production streaming repair.

## Test-only adapter contract

For legacy `json()`-only injected fixtures, expose an **explicit test adapter** that returns a known already-parsed JSON object and records that it has **no authenticated wire-byte count**. It must not claim Content-Length or byte-budget enforcement, and production response handling must never silently switch to `JSON.stringify(await json())`. Tests requiring wire authenticity must inject `body.getReader()` and raw `Uint8Array` chunks instead. Preserve JSON parser semantics (duplicate keys, escapes, whitespace) by parsing the original decoded wire text once.

## Narrow repair seam (no implementation change here)

1. Introduce one private byte-metered reader shared by OK and non-OK paths. Count actual `Uint8Array.byteLength` incrementally using `chunk.byteLength > cap - total`, reject/cancel at the first excess. Treat Content-Length as advisory: valid oversized declarations may fail early, but all missing, malformed and false declarations still require actual-byte counting. Specify whether claimed/observed mismatches are failures.
2. Race fetch and every read against one deadline that settles even when fetch/read/cancel ignores abort; do not await a hanging cancel. Release readers and listeners, handling late promises.
3. Decode at most cap bytes with fatal UTF-8 decoding and parse JSON once for 200. On 400/503, bound details separately to a small byte limit or omit them. Ensure no unbounded detail read, and avoid leaking diagnostic content via thrown/logged errors.
4. Keep the local fallback, sanitized `providerError`, and existing hybrid-advisory success for text/json test adapters. Add an integration oracle on streams rather than calling eager text() in production.
5. Verify method/HTTP/error compatibility with this fixture and a new repaired-stream fixture, including zero-length chunks, declared-vs-actual mismatches, and abort-ignoring stream operations.

## Bounded follow-ups

1. Independent non-OK diagnostic byte-budget and redaction oracle (400/503, oversize before excerpt).
2. Content-Length policy/property matrix (malformed, absent, mismatched, integer overflow).
3. Stream-only integration parity and explicit json()-only adapter compatibility oracle.

No network, CI, live provider, original checkout, source implementation, deploy or hardware access occurred.
