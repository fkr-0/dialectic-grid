# DG07 — bounded HTTP 400/503 diagnostic redaction oracle

## Identity and boundary

- OCP task: `DIALECTIC-GRID-DG07-HTTP-ERROR-DETAIL-ORACLE-E42D11-20261121-36ACA1`
- Catalog prompt: `dialectic-grid-dg07-http-error-detail-oracle-e42d11-20261121-36aca1`
- Parent OCP: `DIALECTIC-GRID-20261121-DG07-STREAM-HTTP-PARITY-09ECB3-20261121-E42D11`
- Pinned baseline: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-74bd0ad6` (clean at pinned HEAD before this task)
- Ownership: this report and `07-fu-http-error-oracle-e42d11.test.mjs` only. Production source unchanged.

The parent report was available and read from
`/home/user/.ws-bridge/worktrees/dialectic-grid-07c7f470/docs/release-review/07-fu-stream-http-parity.md`.
Its SHA-256 is `e6d5c224d99d6678c90fe62e5749739e8dd91191ddb80a3d8fe854e882950a33`.
The companion parent test SHA-256 is
`765a411b5384db630197e0aff34604e60ad38d3256d8d4e0fd1a67f547f175c8`.
The report is not present at the pinned HEAD or in the original checkout. The recorded parent-worktree copy is the evidence source used here.

## Pinned source trace

Source file: `web/analysis.mjs`.

| Lines | Behavior | Consequence |
|---|---|---|
| 8 | `MAX_PROVIDER_RESPONSE_BYTES = 256 * 1024` | This limit is a constant, not a stream reader budget. |
| 629–636 | Non-OK branch awaits `response.text()`, then calls `excerpt(..., 240)`; read failures are swallowed and a status error is thrown. | The full decoded body must resolve before the 240-character excerpt can be made. No byte cap or early cancellation exists in this branch. |
| 632 | `excerpt(await response.text(), 240)` | Eager materialization point. A huge body is fully consumed and represented as a string before excerpting. |
| 636 | Raw excerpt is appended to the provider `Error.message`. | Up to 240 characters of server-controlled diagnostic text can enter direct provider errors, including credentials/secrets echoed by the provider. This is truncation, not redaction. |
| 643–647 | AbortError conversion and timer cleanup | The timer aborts the fetch signal; this function does not separately race/limit a body-text read. |
| 525–534 | `analyzeGrid` catches provider failures, nulls `semanticProvider`, sets a fixed `providerError`, and changes engine mode to local. | The public analysis report keeps local results and does not include the raw server diagnostic. |
| 639–640 | Successful responses also await full `text()` before checking `raw.length > 256 KiB`. | Adjacent, out-of-scope finding: successful-body cap is also post-materialization and uses UTF-16 code units, not wire bytes. |

## Offline oracle results

Command:

```sh
node --test docs/release-review/07-fu-http-error-oracle-e42d11.test.mjs
```

**6/6 tests passed.**

The tests use only Node's built-in `Response`, `ReadableStream`, a synthetic fetch function, and a deterministic local snapshot. No network, live provider, browser, hardware, CI, or deployment was used.

| Test | Observed result |
|---|---|
| HTTP 400 with a 2-MiB stream | All 2,097,152 bytes are consumed; `response.text()` resolves to a 2,097,152-character string before the 240-character excerpt/error is produced. |
| HTTP 503 with a 2-MiB stream | Same eager full-body materialization as 400. |
| Non-OK response missing `text()` | The thrown error becomes status-only: `AI endpoint failed with HTTP 400`. |
| Non-OK `text()` rejects | The read exception is swallowed; the error remains status-only and the read exception's secret text is absent. |
| Secret-bearing diagnostic | Direct `provider.analyze()` error contains the secret-bearing excerpt. `analyzeGrid()` exposes only the fixed generic fallback, preserves the local cells and revision, and serializes no test secret. |
| Hanging `text()` | With a 15-ms provider timeout, the AbortSignal is aborted, but a synthetic `text()` promise that ignores the signal remains pending after 45 ms; the provider promise settles only after the test releases that promise. |

Important measurement boundary: the 2-MiB test proves complete byte consumption and a full-length decoded JavaScript string before excerpting. It does not claim an exact V8 heap-peak measurement. The second allocation/copy behavior of normalization is a possible additional cost, not measured here.

## Diagnostic and fallback classification

- **Direct provider error:** unsafe to expose or log. Its message can include the first 240 characters of arbitrary provider-controlled text. A secret echoed near the beginning is therefore reproducibly disclosed to direct callers.
- **Read failure / missing `text()`:** current code suppresses the body-read exception and returns an HTTP-status-only direct error. This avoids disclosing the thrown read error, but does not provide a deadline or bounded read.
- **Public `analyzeGrid` result:** sanitized fixed fallback, local engine mode, null semantic provider, local grid/cells retained. This path currently does not disclose the provider body. The fallback is generic for most provider failures; provider-generated error detail and status are not preserved.
- **Timeout nuance:** a hanging mock/injected `text()` that ignores AbortSignal can outlive the configured timeout. The test proves there is no independent deadline at this seam. It does not prove that every standards-compliant Fetch Response body ignores its linked request signal.

## Bounded non-OK reader repair seam

1. Do not call `response.text()` for non-OK responses. Prefer a status-only error and discard/cancel the body if no diagnostic value is required.
2. If diagnostics are retained, read `response.body.getReader()` incrementally with a small, separate hard byte budget (for example 1 KiB). Count actual `Uint8Array.byteLength`, reject/cancel as soon as the next chunk exceeds `cap - total`, and treat `Content-Length` only as an optional early hint, never as the enforcement mechanism.
3. Give each `reader.read()` an explicit deadline tied to the same request-abort lifecycle. On timeout/overflow, signal abort and issue best-effort cancellation without awaiting a potentially hanging `cancel()`; release the reader lock and detach listeners. The consumer must settle even if a custom/injected read promise ignores abort.
4. Decode only the bounded byte prefix (fatal UTF-8 if diagnostics must be text). Do not include raw provider text in thrown errors or the public fallback. If a private diagnostic is retained for a trusted sink, apply a reviewed allowlist/redaction policy before logging it; the safest default remains status-only.
5. Keep the current public behavior invariant: failed remote analysis must leave local analysis available and must not serialize server body text, secrets, stack data, or raw causes.
6. Add stream tests for exact cap, one byte over, split multibyte characters, invalid UTF-8, empty chunks, body read rejection, abort-ignoring read, cancel rejection/hang, and 400/503 parity. Verify both direct exception fields and the full serialized `analyzeGrid` result.

## Residual unknowns and limits

- No parent parity report existed in the pinned worktree or original checkout; the parent-task artifact in its recorded worktree was available and used.
- No actual network Fetch implementation or live provider was exercised. The hanging-read oracle uses an injected body reader that deliberately ignores the request signal.
- Exact memory peak, garbage-collection timing, and runtime-specific allocation amplification were not measured.
- The successful 2xx path has the related late size check at lines 639–640; this task deliberately makes no production edit and does not claim that path is repaired.
- No production fix, merge, commit, push, tag, CI, deploy, or source-checkout edit was performed.

## Artifact integrity

- Test: `docs/release-review/07-fu-http-error-oracle-e42d11.test.mjs`
- Test SHA-256: `55413e977f73ae7855ebdacc5cd9ddc1fe7e1f942df6a255beb12a557d37cdc8`
- Test lines: 157
- Test count: 6 (pass 6, fail 0)
- Report SHA-256: computed after this file is written and recorded in the task checkpoint/final receipt.
