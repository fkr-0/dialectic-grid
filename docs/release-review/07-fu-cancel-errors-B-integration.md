# DG07 cancel-errors B: bounded body-reader integration oracle

- OCP: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-INTEGRATION-20261121-DDC9D6`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: documentation and isolated test model only; no source edits or provider calls.

## Findings

1. **Confirmed baseline failure:** `createOpenAICompatibleProvider` awaits `response.text()` on non-2xx and `response.json()` on 2xx with no post-fetch abort race. With an abort-ignoring 503 text promise, the signal aborts but the operation remains pending (the timeout is cleared only when the outer operation settles). `07-fu-cancel-errors-B-integration.test.mjs` independently reproduces this.
2. **Compatibility constraints:** HTTP 400 and 503 must retain their original status in thrown errors, with bounded optional diagnostic text. Normal 200 payloads must still reach `extractAssistantContent` and `parseJsonObject`; JSON-only fake responses without `body.getReader` are part of the test seam.
3. **Cancellation:** once abort wins, call `reader.cancel()` at most once and do not await it. Synchronous throw, rejected Promise, and forever-pending cancel must not replace the deadline outcome. The standalone model verifies settlement, but Node's isolated child-process test in `07-fu-cancel-errors-B.test.mjs` is the stronger oracle for unhandled rejection behavior.
4. **Byte budget:** a streaming 503 response exceeding the diagnostic budget should retain `HTTP 503` with no unbounded diagnostic. For 200, overflow must be an explicit bounded-body error (never silently parse truncated JSON). The diagnostic text limit and raw byte limit are distinct; UTF-8 decoding must occur after the bytes have been bounded.
5. **Unresolved integration edge:** fallback `response.json()`/`text()` can ignore AbortSignal. A `Promise.race` with a registered abort listener bounds the caller's wait, but cannot force an uncooperative fake response to stop work. Always remove that listener on both outcomes. Native fetch stream and response-consumption behavior needs separate validation.

## Bounded patch design (proposal, not applied)

1. Add one internal body-consumption helper accepting `response`, `signal`, byte budget and parsing mode; prefer `response.body.getReader()` if present, fallback to `response.json()`/`text()` for fake compatibility.
2. Install abort listener before any asynchronous body read; race each `read()` against abort. Handle the abort that occurs between reader acquisition and listener registration. Remove listener in `finally`.
3. `cancelOnce()` synchronously marks itself used and swallows both synchronous and asynchronous cancellation failures with `Promise.resolve(reader.cancel()).catch(() => {})`; never await cancel.
4. Count actual `Uint8Array.byteLength` before accumulation and stop at an inclusive limit. Decode after reading; keep error diagnostics separate from successful JSON payload budget. Preserve original HTTP status on every non-2xx path, even when diagnostic reading fails, overflows or times out; distinguish deadline from HTTP response status using an explicit error policy.
5. Only then replace the two direct body reads in `createOpenAICompatibleProvider`; keep `extractAssistantContent` and `parseJsonObject` unchanged and test both streaming and JSON-only cases.

## Test command and expected transcript

`node --test docs/release-review/07-fu-cancel-errors-B-integration.test.mjs`

```text
✔ pinned production 400/503 diagnostics keep status and short text
✔ pinned production accepts JSON-only fake on HTTP 200
✔ candidate streaming 400/503 retains HTTP status and bounded diagnostic
✔ candidate streaming HTTP 200 parses JSON and preserves payload structure
✔ candidate JSON-only fake remains compatible with no body/getReader
✔ candidate abort with cancel throw settles without losing the timeout reason
✔ candidate abort with cancel reject settles without losing the timeout reason
✔ candidate abort with cancel hang settles without losing the timeout reason
✔ candidate over-budget diagnostic preserves HTTP status rather than surfacing byte error
✔ pinned production 503 text hang ignores timeout after fetch fulfillment
ℹ tests 10
ℹ suites 0
ℹ pass 10
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
```

The test models a proposed integration seam and does not assert that the pinned provider has already been fixed. Results are local-only, deterministic fakes, without a live provider.

## Canonical follow-up dispatch receipts

- `prompts/20261121-dg07-integration-fallback-listener-oracle-ddc9d6.md`: sent, ref `a7731`, operator reported `running`.
- `prompts/20261121-dg07-integration-http-status-oracle-ddc9d6.md`: sent, ref `d990f`, operator reported `running`.
- `prompts/20261121-dg07-integration-success-budget-oracle-ddc9d6.md`: actual dispatch attempted, OCP `DIALECTIC-GRID-20261121-DG07-INTEGRATION-SUCCESS-BUDGET-ORACLE--20261121-F8533A`, terminal `blocked_retriable` after `browser-delivery` readiness timeout (`composer=false`, `titleReady=false`, no confirmed delivery). Prompt file is preserved; no blind retry or manual browser fallback.

These are operator receipts, **not** evidence that follow-up tests have completed.
