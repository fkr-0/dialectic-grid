# DG07 HTTP error byte budget — independent host proof

- OCP: `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-BYTE-BUDGET-20261120-6229DC`
- Follow-up identity: `DG07-WIRE-HTTP-ERROR-BYTE-BUDGET-20261120-B`
- Baseline: `25b4265`; candidate `7f07e44` in `agent/dg-040-web-analysis`
- Source: **read-only**. Test: `node docs/release-review/07-fu-wire-http-error-byte-budget.proof.mjs`; optional `DG_ANALYSIS_MODULE=/path/to/pinned/web/analysis.mjs`.
- No provider/network access. The fake fetch returns a WHATWG ReadableStream and instruments source `pull`, source bytes, `cancel`, and `response.text()` calls.
- Reference `docs/release-review/07-followup-stream-budget.md` exists in the candidate commit as a task brief, not as completed test evidence. Requested `07-fu-wire-http-error.md` was absent both in the original workspace and at candidate commit; this report therefore does not claim to review its conclusions.

## Observed matrix (Node fake fetch)

Each row holds for both HTTP 400 and 503, for each Content-Length header: absent, falsely `1`, and falsely `N+4096`. Thus 18 cases.

| Body N (bytes) | pull/read calls | bytes enqueued and read | source cancel calls | response.text calls | result |
| ---: | ---: | ---: | ---: | ---: | --- |
| 262143 | 33 | 262143 | 0 | 1 | HTTP status error with excerpt |
| 262144 | 33 | 262144 | 0 | 1 | HTTP status error with excerpt |
| 262145 | 34 | 262145 | 0 | 1 | HTTP status error with excerpt; **budget exceeded** |

Each nonempty pull enqueues at most 8192 bytes; the final pull closes the stream. Calls here count `pull()` invocations including final close, not client `reader.read()` calls: `response.text()` does not expose those. The exact client-level read count is **not observable** in this fixture. The stream is exhausted, not canceled.

| Chunk sizes | source pulls | bytes | cancel calls |
| --- | ---: | ---: | ---: |
| 131072 + 131072 | 2 | 262144 | 0 |
| 131072 + 131073 | 2 | 262145 | 0 |
| 1 + 1 + 262143 | 3 | 262145 | 0 |

The fake supplies no Content-Length on multichunk runs. All chunks are fully consumed, including the over-budget final chunk.

## Mechanism and decision

Candidate `web/analysis.mjs` HTTP-non-OK branch invokes `excerpt(await response.text(),240)` without a pre-read byte limit. `MAX_PROVIDER_RESPONSE_BYTES=256*1024` applies only to successful response text as a **JS string length** check, and not to HTTP errors. The error excerpt bound reduces displayed text, not memory or transport consumption. Header values are ignored. `finally` clears timeout, but does not cancel body on over-budget error.

**Safest budget semantics**: define a 262144-octet cap on *decompressed response-body bytes visible to JS*, not UTF-16 code units, not Content-Length, and not encoded wire bytes. If the desired security policy is raw network-wire bytes, enforce separately in transport/proxy; fetch's stream cannot reliably expose them. Iterate `response.body.getReader().read()`; add `value.byteLength` before storing/decoding, stop and `await reader.cancel()` when cumulative bytes exceed 262144. At equality, permit the body but require EOF to establish that it does not exceed the cap: an additional read may return a chunk over the cap. Large individual chunks can therefore over-deliver bytes before JS detects excess; strict socket-level buffering is not guaranteed by this approach. Retain bounded diagnostic prefix and avoid interpolating credentials, URLs or untrusted body into unbounded logs. Use streaming UTF-8 TextDecoder with explicit replacement semantics. Never trust Content-Length to authorize a larger read; malformed/understated headers must not bypass enforcement. Ensure cancellation and timeout/AbortSignal behavior are tested separately.

**Pass criteria**: all 4xx/5xx cases with `N<=262144` preserve status and bounded safe excerpt; `N=262145` rejects as oversize irrespective of header, with prompt cancellation when additional bytes are detected; no `response.text()` on streaming responses; no unbounded retained buffers; no external fetch. **Current candidate: FAIL** for enforcement/cancellation; status propagation and excerpt bound: PASS. No source fix performed.

## Evidence boundaries

The test runs Node's WHATWG stream and a stub text method; it is a behavioral proof of candidate provider code but not a network-wire or browser transport measurement. It proves full body consumption up to N=262145, not arbitrary upper-body size or infinite-stream behavior. Over-delivery in `pull` may be queued in advance. No real API, CI, deployment, original-source edit, or Git mutation was performed.
