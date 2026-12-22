# DG07 — UTF-8 resource oracle (FU-3)

Identity: DG07-UTF8-ORACLE-FU-RESOURCE-20261121-C; OCP DIALECTIC-GRID-11-20261121-C92281.

Pinned HEAD: 25b4265de3afcd0847f22a4fe389b73e6662857a. Host-only, no source edits or live provider.

## Finding

At web/analysis.mjs the success path awaits response.json(), and the HTTP-error path awaits response.text() before truncating its diagnostic. Neither accesses response.body, invokes getReader/read/cancel, examines Content-Length nor measures UTF-8 bytes. Thus synthetic iterators remain unread regardless of byteLength, empty chunks or malformed done/value. The fake object measures API calls, **not** native fetch buffering or physical memory held inside Response.json().

Run: node tests/07-utf8-resource-oracle.mjs. Every case reports read=0, cancel=0, bodyGets=0. Success envelopes pass; explicit JSON rejection and HTTP 503 fail. Cases: zero-byte infinite iterator, single 16MiB chunk, 262144 and 262145 octets, cross-realm and detached buffers, throwing body getter, malformed/missing done, Content-Length mismatches, JSON reject and non-OK HTTP. The JSON reject is immediate (no timer scheduling); delayed settlement remains for independent verification.

## Repair constraints

* Count decoded body bytes from each read before retaining or decoding; cap 262144 inclusive means equality requires EOF, 262145 must reject.
* Bound empty-read loops separately from byte caps. Cancellation must settle even with stalled read/cancel; clean up abort listeners.
* Define validation for done/value and detached/cross-realm views; huge chunks can already be allocated by upstream transport.
* Do not trust Content-Length as enforcement and do not claim on-wire byte limits from post-decompression JavaScript chunks.
* Bound HTTP diagnostic consumption, not merely the constructed excerpt.

This oracle cannot prove native Response memory ceilings, wire framing, cancellation race behavior or Content-Length delivery semantics.
