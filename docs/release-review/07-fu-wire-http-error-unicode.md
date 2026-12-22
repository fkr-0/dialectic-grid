# DG07 HTTP-error Unicode parity — independent host-only review

- Canonical OCP: `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-UNICODE-PARITY-20261120-80E66C`
- Inner identity: `DG07-WIRE-HTTP-ERROR-UNICODE-20261120-D`
- Reviewed candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (isolated worktree); baseline requested `25b4265`.
- Scope: `web/analysis.mjs` lines 24–27 and 629–635. No provider/network, no implementation changes.
- Previous `docs/release-review/07-followup-stream-budget.md` is an OCP assignment/prompt, not a published verification outcome.

## Finding

**FAIL — unicode-safe excerpt and UTF-8 byte-bound parity.** On an HTTP non-OK response the implementation awaits the **entire** `response.text()`, calls `excerpt(..., 240)`, and `excerpt` normalizes whitespace before using JavaScript `String.length` and `slice(0,239)`. Both count UTF-16 code units, not UTF-8 bytes or Unicode scalar values. The slice can leave an unmatched high surrogate. No error-body byte cap applies; `MAX_PROVIDER_RESPONSE_BYTES = 262144` is enforced only on the successful response path (and there via string length, also UTF-16 units).

## Reproducible Node proof (Node native APIs, fake fetch, no network)

Executable proof: `node docs/release-review/proofs/07-http-unicode-proof.mjs` (exit 0, 13 cases). The equivalent minimal fake-fetch setup is: instantiate `createOpenAICompatibleProvider({endpoint:"https://invalid.example",model:"x",fetchImpl:async()=>({ok:false,status:500,text:async()=>body})})` and `analyze({snapshot:{},localReport:{cells:[],totals:{},summary:""}})`. Capture `error.message`, `message.length`, `Buffer.byteLength(message)`, and lone surrogate detection with `/[\\uD800-\\uDBFF](?![\\uDC00-\\uDFFF])/g`.

| Input/body | Observed output | Exact counts |
|---|---|---|
| 238 `a` + `😀` + `z` | HTTP 500 message ends in isolated `\\uD83D…` | full message **274 UTF-16 units**, **278 UTF-8 bytes** (Node replacement encoding), **1 lone high surrogate** |
| `😀` repeated 200,000 times | HTTP 413 excerpt ends in isolated `\\uD83D…` | **274 units**, **516 UTF-8 bytes**, **1 lone high surrogate**; source body **400,000 units / 800,000 UTF-8 bytes** |
| `" \\r\\n\\tfoo\\u0000bar\\u0007\\r\\n baz  "` | spaces/CRLF/tab normalize, embedded NUL/BEL survive | message **46 units / 46 bytes**, control count **2** |
| text-only fake Response `{ok:false,status:429,text:()=> "rate limited"}` | `AI endpoint failed with HTTP 429: rate limited` | text-only response compatible |
| JSON-only fake Response `{ok:false,status:429,json:()=>({message:"rate limited"})}` | `AI endpoint failed with HTTP 429` | diagnostics absent (non-OK branch has no `json()` fallback) |
| text accessor throws | `AI endpoint failed with HTTP 429` | error body swallowed by deliberate catch |

The leading error prefix in the HTTP 500 case is 34 UTF-16 units; 239 excerpt units + U+2026 => 240 excerpt units. A lone high surrogate encodes to the replacement scalar (3 UTF-8 bytes), not the original emoji; hence byte counts diverge. `"😀".slice(0,1)` gives an isolated `\\uD83D` (1 unit, 3 encoded bytes); 120 complete emojis give **240 UTF-16 units** but **480 UTF-8 bytes**, whereas 240 ASCII letters give **240 units / 240 bytes**.

### Byte-stream parity control

`TextDecoder` in incremental mode (`decode(chunk,{stream:true})` followed by `decode(rest)`) correctly reconstructs `a😀b` for split offsets **2, 3, 4, 5** in the six-byte UTF-8 sequence: **4 UTF-16 units, 6 UTF-8 bytes, 0 replacements** at each split. A fresh decoder per chunk is not equivalent. Malformed inputs under default replacement decoding:

| Raw UTF-8 hex | Input bytes | Decoded | Decoded units | Re-encoded bytes | U+FFFD count |
|---|---:|---|---:|---:|---:|
| `F0 9F 98` (incomplete) | 3 | `�` | 1 | 3 | 1 |
| `C0 AF` (overlong) | 2 | `��` | 2 | 6 | 2 |
| `ED A0 80` (surrogate encoding) | 3 | `���` | 3 | 9 | 3 |

These controls test Node decoder behavior, **not** an already present streaming implementation: the candidate calls `response.text()` directly.

## Narrow corrective design (proposal only)

1. Bound the *raw error body* at the byte-reader boundary (e.g. a separately documented error excerpt budget), count received `Uint8Array.byteLength`, and cancel the reader after the limit; do not rely on `Content-Length`.
2. Decode incrementally using one `TextDecoder` with `stream:true`, finish with one flush. Choose/report `fatal:false` replacement behavior for malformed input. Avoid slicing a partial UTF-8 sequence as a final body without specifying replacement behavior.
3. Normalize CRLF/whitespace consistently, explicitly replace or escape C0 control characters and U+007F before including arbitrary server text in errors/reports.
4. Truncate by full Unicode code points (or grapheme clusters if visual integrity is promised), separately enforce UTF-8 *output* byte budget with `TextEncoder` (and account for the appended ellipsis).
5. Retain text-only Response compatibility; decide whether JSON-only non-OK fakes should intentionally provide status-only diagnostics. Test the chosen contract.
6. Verify actual `ReadableStream` body, abort/cancel, oversized chunk, byte-exact boundary and timeout in independent follow-ups. Do not claim UTF-8 stream validation from text-only mocks.

## Three independent bounded follow-up seams

- **UTF8 boundary reader:** split astral scalar across every byte offset, invalid sequence replacement/fatal policy, actual stream cancellation at budget.
- **Sanitization and Unicode excerpt:** CRLF, NUL/BEL/DEL, combining marks, ZWJ emoji, output byte ceiling and valid Unicode invariant.
- **Response-shape parity:** native text-only, JSON-only fake, body-locked/throwing text, header mismatch, timeout/abort and diagnostic fallback policy.

All counts above are directly observed in a single Node no-network run on the candidate; no source fix or external E2E was performed.
