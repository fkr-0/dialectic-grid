# DG07 UTF-8 FU-B-3 — HTTP diagnostic byte budget and abort seam

- Canonical identity: `DG07-UTF8-FU-HTTP-ABORT-BUDGET-20261121-C`
- Parent: `DIALECTIC-GRID-11-20261121-D75CF5`
- OCP task: `DIALECTIC-GRID-DG07-UTF8-INTEGRATION-FU-B-3-20261121-20261121-A09C05`
- Baseline HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: observational; no provider source edits, no live network/provider, no deploy.

## Reproduction

```sh
node --test docs/release-review/dg07-utf8-http-abort-fu-c.test.mjs
```

Observed: 7 passed, 0 failed (Node test runner, 21 November 2026). All fetches are injected and the URL is only a sentinel.

## Raw-byte ceiling versus excerpt

| Case | Input bytes | Consumed / behavior | Observed body byte ceiling | Intended bounded policy |
| --- | ---: | --- | --- | --- |
| Native Response HTTP 400, 120,000 astral symbols | 480,000 | Entire response read by `text()`; output shortened to <=240 UTF-16 code units | None | 4,096 inclusive bytes (proposal) |
| Native Response HTTP 503, 4 chunks | 480,000 | All enqueued chunks consumed; `cancel()` not called | None | 4,096 inclusive bytes |
| Duck-typed HTTP 400, 300,000 astral symbols | 1,200,000 | `text()` resolves huge string, independent of `body.getReader`; excerpt shortened after await | None | Legacy fallback explicitly unmetered or rejected |
| Duck-typed HTTP 503, rejecting `text()` | Unknown | Rejection suppressed; status-only error | None | Preserve status, sanitize details |
| Abort-aware duck-typed HTTP 503 | Pending | Abort rejects `text()`; status-only error | Depends on fake | Explicit bounded settlement |
| Abort-unaware duck-typed HTTP 503 | Pending | Signal aborted, promise unsettled at +45ms; manually resolved | None | Deadline-raced settlement |
| Native Response 503 detached stream | Pending | Signal aborted, `text()` unsettled at +45ms; no cancellation; manually closed | None | Deadline and reader cancellation |

The **4,096-byte limit is a proposed policy**, not a feature of HEAD. A 240-character excerpt is not a byte budget; Unicode astral characters occupy four UTF-8 bytes and two UTF-16 code units. No test claims actual remote HTTP transport behavior, and native `Response` built around a detached user stream is not identical to an undici network fetch.

## Lifecycle and settlement

At `web/analysis.mjs` provider code, a timer calls `controller.abort()`; HTTP error details await `response.text()` without an independent deadline race. The timer clears only after settlement. Our abort-aware fake rejects and the inner catch suppresses the `AbortError`, producing HTTP status rather than the outer `AI endpoint timed out` message. Abort-unaware fake and a native `Response` over a detached stream remain pending past the timer; their tests explicitly release/close them to avoid fixture hangs.

The provider itself registers **zero abort event listeners** and removes **zero**: no provider-owned add/remove listener balance exists to verify at this HEAD. Our injected abort-aware fake adds one `{once:true}` listener, which fires once; that is fixture behavior, not a provider lifecycle guarantee. Baseline does not acquire a reader or call `reader.cancel()`; native error body completes naturally. Cancellation exactly-once semantics and listener cleanup for a future reader remain UNKNOWN.

## Minimum integration proposal (not implemented)

1. For native/stream-capable responses, use a bounded byte-reader with a per-error 4,096-byte inclusive ceiling, checking `Uint8Array` and cumulative `byteLength` before retaining/decoding. On overflow, cancel the reader once without awaiting an indefinitely hanging `cancel()`. Preserve HTTP status even if diagnostics fail.
2. Define deadline settlement separately from transport AbortController: race read with a single timeout/abort outcome, detach or settle late rejections safely, and remove listeners in `finally`. Tests must assert listener add/remove counts and exactly-once cancellation across abort-before-reader, late-read, and cancel-rejection races.
3. Decode bounded UTF-8 with an explicit malformed-byte policy; sanitize and truncate to 240 displayed characters **after** enforcing raw-byte budget. Keep complete status/error identity even on truncated or invalid detail.
4. For duck-typed `text()`-only responses, choose explicitly between a compatibility fallback without a truthful byte guarantee and a strict rejection policy. Never label fallback metered. Keep the current JSON-only success contract distinct.
5. Validate against native `Response`, duck-typed fakes, and a separate transport-level fixture before asserting actual wire memory bounds; Node Fetch may buffer data before application reads.

## Unknowns and separation

- The exact error-byte ceiling and UTF-8 malformed-byte display policy are unapproved proposals.
- Native real-network fetch abort/cancellation behavior, internal buffering, and reader memory retention are not proven by detached Response tests.
- `text()` may settle in a real Fetch runtime upon abort, but arbitrary injected thenables are not required to honor signals.
- No provider fallback engine behavior is changed, and no source or production transport was modified.

Related baseline: `docs/release-review/dg07-utf8-fu-integration-oracle.md` and its Node test.
