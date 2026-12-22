# DG07 — bounded JSON streaming migration seam

- OCP: `DIALECTIC-GRID-20261120-DG07-JSON-STREAM-SEAM-20261120-09ECB3`
- Logical identity: `DIALECTIC-GRID-07-JSON-STREAM-SEAM-20261120-C`
- Parent: `DIALECTIC-GRID-07-FU-WIRE-JSON-FALLBACK-PROMPT-20261120-0926EC`
- Pinned source: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`; baseline `25b4265`.
- Scope: offline Node fixtures only; no source edits, network, deployment, or producer calls.
- Command: `node --test docs/release-review/07-fu-json-stream-seam.test.mjs` (5/5 pass on 2026-11-21).

## Confirmed source seam

`web/analysis.mjs:607-649` sets AbortController timeout, but `response.text()` eagerly allocates the complete body, then `raw.length > 262144` checks UTF-16 code units, not bytes. Neither response stream nor content-length is consulted. `response.json()` fallback likewise parses before checking any bound and serializes a potentially lossy representation. Non-OK HTTP bodies at lines 629-636 also use an unbounded `response.text()`. `parseJsonObject` independently counts assistant-content UTF-16 units (line 585); that is an additional semantic limit, not a wire limit.

These facts are independent of network access; the pinned implementation is invoked with synthetic fetch returns.

## Host-only results

| Scenario | Observation | Required invariant |
| --- | --- | --- |
| UTF-8 astral padding >256KiB but UTF-16 length below cap | Baseline accepts hybrid provider result | Count **received bytes**, before decode/parse |
| Exactly 262144-byte stream | Prototype accepts (including trailing whitespace in fixture) | Limit is inclusive |
| 262145-byte stream | Prototype rejects and cancels | Stop at first excess byte, no further read |
| U+1F600 split over 1+2+1 bytes | Prototype decodes correctly | Fatal UTF-8 decode across chunk boundaries |
| Truncated multibyte codepoint | Prototype rejects | No replacement-character permissiveness |
| content-length claims 12, body > cap | Prototype rejects | Treat header as advisory, never authoritative |
| Never-resolving read / cancel ignored | Abort-signal race rejects within timeout | Timer must settle caller even when mock ignores abort |
| `text()` never settles despite signal abort | Baseline remains pending past configured 10ms (observed at 40ms) | Race awaited body operation against timeout |
| Non-OK HTTP detail | Source performs unbounded text read | Bound or omit error-body diagnostic |
| JSON-only injection | Already proved by sibling 07-fu-wire-json-fallback | Reject in production or label unmetered test-only |

Prototype `boundedReader` lives **only in the test fixture**. Its assertions demonstrate feasibility, not integration, and it is not proposed for copy/paste unchanged: a production implementation must arrange one abort listener/promise per read with reliable listener cleanup, avoid awaiting an indefinitely blocked `cancel()`, release reader lock, and not eagerly retain more than cap bytes.

## Narrow repair design (no production changes)

1. Introduce a private reader helper for OK and non-OK responses: use `body.getReader()`, increment `value.byteLength` with overflow-safe comparison `chunk.byteLength > cap - total`, and stop before append on excess. Validate chunks as `Uint8Array`. A declared Content-Length > cap may fail early, but missing, malformed, underestimated and inconsistent headers must never bypass actual-body counting. Optionally fail closed on *any* declared vs observed mismatch; decide policy explicitly.
2. Establish a deadline that covers fetch **and** each body read, including abort-ignoring promises: race operations against a single deadline rejection. Abort and fire-and-forget cancel on expiry/overflow, without waiting indefinitely for cancel; clean up timers/listeners and handle late resolution/rejection. Cancellation by the caller must likewise settle; do not mislabel arbitrary errors as timeout.
3. Decode accumulated <=cap octets once with `TextDecoder('utf-8',{fatal:true})`. Parse JSON once. Preserve exact decoded JSON semantics (whitespace, literal escapes, duplicate-key last-wins). This is a wire-byte limit, not a semantic object-size limit.
4. Preserve json()-only injected transport compatibility only behind an explicit test adapter, or fail closed when the body is unreadable in the production adapter. Any `JSON.stringify(await response.json())` size check cannot prove raw wire bytes; do not silently call it bounded.
5. Preserve local-analysis fallback and sanitized provider-error string for bad content, budget, malformed UTF-8, mismatched headers, timeout and transport errors. Preserve `AbortError` classification but distinguish caller cancellation from internal timeout.
6. Add integration regression fixtures that inject stream-only fake fetch and assert end-to-end advisory/local modes; verify provider envelope parser, assistant-content checks and error-response path remain compatible.

## Adjacent work / non-overlap

- `07-fu-wire-json-fallback.md` independently proves the JSON-only representation bypass and exotic injected objects; this report does not redo adapter characterization.
- `07-followup-stream-budget.md` is a broad task brief; this report supplies an executable narrow migration seam and a bounded-reader model.
- No live transport or original source was modified. The suite models a prospective reader, so it does **not** establish an implemented fix.

## Next independent checks

1. Byte-budget and UTF-8 oracle, including adversarial chunk/source types and cancellation accounting.
2. Timeout and cancellation integration race oracle, including late rejection and cancellation that itself never resolves.
3. HTTP non-OK diagnostic and content-length policy parity, preserving sanitized local fallback.

Hardware, deployment, CI and remote provider gates remain closed.
