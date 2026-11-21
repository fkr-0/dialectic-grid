# DG07 stream abort and chunk boundary review

- OCP: `DIALECTIC-GRID-07-FU-WIRE-ABORT-PROMPT-20261120-3AA073`
- Parent: `DIALECTIC-GRID-07-FU-WIRE-BYTE-STREAM-20261120-A-20261120-21EC22`
- Baseline: main `25b4265`; inspected `agent/dg-040-web-analysis` at `7f07e44`
- Scope: host-only; no network, production fetch, source edit, push, tag, CI or deploy
- Existing overlap: `07-followup-stream-budget.md` requests broad stream/size/timeout coverage; this report specifically measures cancellation and chunk boundaries

## Reproduction

```sh
node --test docs/release-review/07-fu-wire-abort.test.mjs
```

Node builtin test runner: **5 tests passed, 0 failed**, 2197.75 ms. All `fetchImpl` instances are injected local mocks; endpoint `example.invalid` is never accessed.

| Scenario | Actual bytes read | Declared Content-Length | Observed |
|---|---:|---:|---|
| ASCII JSON envelope + padding, 1-byte chunks | 262144 | 263044 | accepted |
| Same, 1-byte chunks | 262145 | 2 | rejected `too large` only **after full read** |
| ASCII envelope, mixed 13/4096/7/8192 chunks | 262144 | 263044 | accepted |
| Same mixed chunks | 262145 | 2 | rejected after full read |
| `response.text()` throws | n/a | n/a | original non-AbortError propagated |
| delayed stream (15 ms/chunk), timeout 20 ms, abort-aware mock | one or more 1-byte chunks | truthful | `timed out`, signal aborted, stream producer errors itself |
| abort-ignoring `response.text()`, 35 ms vs timeout 5 ms | envelope length | unspecified | **succeeds despite aborted signal** |
| HTTP 503 whose `text()` rejects | n/a | unspecified | reports HTTP 503 without body detail |

The 262144/262145 tests deliberately count UTF-8 bytes on ASCII data (equal to JS code units). They **do not** establish UTF-8 byte bounds for multibyte content; that is delegated separately.

## Implementation observations

`web/analysis.mjs` at `7f07e44`:

- `MAX_PROVIDER_RESPONSE_BYTES = 256 * 1024` at line 8.
- Around lines 596–651, an `AbortController` timeout signals abort; no independent deadline races `fetchImpl` or `response.text()`, and no explicit `reader.cancel()`.
- Successful body: `await response.text()`, then `raw.length > 262144`. This is a JS UTF-16 code-unit cap applied **after** all bytes have been buffered. Content-Length is never examined.
- HTTP error: `await response.text()` is also unbounded, and read exceptions are swallowed before the status error.
- AbortError becomes `AI endpoint timed out` even if abort originated elsewhere; other rejections propagate.
- JSON-only injected mocks take the `response.json()` fallback, with no incremental byte accounting.

## Browser versus injected mock

With actual browser `fetch`, abort ordinarily terminates pending fetch/body consumption. The fake-fetch contract does not enforce that: an injected `text()` ignoring its signal can settle successfully after the timer fires, as the test proves. Conversely, the test's abort-aware stream explicitly checks `signal.aborted` and calls `controller.error(new DOMException(...))`; it **does not prove the provider cancels a reader**. A `ReadableStream` returned by a mock is not automatically wired to `AbortSignal` merely because the mock accepts a signal.

The 1-byte test establishes boundary invariance only for fully consumed ASCII bodies; it does not establish bounded memory consumption or early cancellation. `Content-Length` lying in either direction has no effect in this implementation because it is unused.

## Minimal fix proposal (not applied)

1. For real `Response.body` readers, read `Uint8Array` chunks, add `byteLength` before decoding, reject immediately when accumulated bytes exceed 262144, and `cancel()` the reader in `finally` on rejection/timeout. Use a streaming `TextDecoder` with `fatal: true` or documented replacement behavior. Do not trust Content-Length as the definitive size.
2. Race fetch *and each pending reader read* against a true deadline; abort the controller at timeout and ensure races do not leave unhandled rejections. Distinguish external abort from timed-out abort. Make reader cancellation best effort with a bounded cleanup, since hostile mocks can ignore `cancel()`.
3. Bound error bodies too, including HTTP 4xx/5xx; preserve status on read errors. Keep a separately bounded JSON-only mock fallback, clearly labeled non-streaming and not an enforced wire-byte limit.
4. Test mixed chunks, UTF-8 split sequences, dishonest length, never-resolving reads, abort-before/after headers, delayed error bodies, and signal/cancel behavior. A full transport deadline and adversarial HTTP error review are covered by sibling DG07 tasks; avoid duplicate ownership.

## Operator follow-ups and current blocker

Three distinct, executable prompt files are preserved:

- `prompts/dg07-wire-abort-reader-cancel-20261120-c.md` — cancellation behavior
- `prompts/dg07-wire-abort-multibyte-20261120-c.md` — UTF-8 byte accounting
- `prompts/dg07-wire-abort-headers-20261120-c.md` — dishonest Content-Length

`chatgpt-ops status` observed admission `allowed:false`, reason `resource health policy blocks admission`; host memory **92.45%**, ceiling **88%**, 42 generating tabs and 45 running tasks. No child dispatch attempted in this unhealthy state; no browser/resource remediation authorized. Dispatch each exact file through native `chatgpt-ops run prompts/<file> --project dialectic-grid --priority 80` only after admission is healthy and check actual OCP receipts. Do not mistake prompt preparation for delivery.
