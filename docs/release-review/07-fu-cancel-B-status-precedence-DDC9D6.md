# DG07 status/deadline precedence oracle — DDC9D6

- OCP: `DIALECTIC-GRID-20261121-DG07-INTEGRATION-HTTP-STATUS-ORACLE-DDC-20261121-934E09`
- Follow-up: `DG07-CANCEL-B-INTEGRATION-FU-HTTP-STATUS-20261121-DDC9D6`
- Parent: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-INTEGRATION-20261121-DDC9D6`
- Pinned baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- No production changes; no network; independently authored reader model.

## Precedence policy and observed tests

| Response | Complete body | Stalled body at deadline | Byte overflow | Invalid UTF-8 | Synchronous read throw |
|---|---|---|---|---|---|
| 400 | HTTP 400 with bounded detail | timeout | HTTP 400, no partial detail | HTTP 400 | HTTP 400 |
| 503 | HTTP 503 with bounded detail | timeout | HTTP 503, no partial detail | HTTP 503 | HTTP 503 |
| 200 | valid JSON value | timeout | explicit byte overflow | decoding error | reader error |

The deadline wins after headers when body consumption has not settled. For a non-2xx completed response, the known HTTP status wins over *diagnostic* collection failures; it must not be masked by an unreadable, excessive, or invalid body. A completed diagnostic can be attached, subject to byte and display limits. A 200 must never turn parsing/transport failures into an apparent HTTP-status error.

## Counterexamples

1. **Production counterexample:** `web/analysis.mjs` awaits `response.text()` for 503 and `response.json()` for 200 after fetch resolves, without an independent post-header abort race. The test supplies abort-ignoring `text: () => never()`; after 30 ms against a 5 ms timeout the signal is aborted but the analysis Promise remains pending. The timer therefore does not bound the operation. A production fix is still required.
2. **Candidate-model counterexample discovered during test development:** an unconditional catch/rewrite of any non-2xx read error to `HTTP 400`/`HTTP 503` also rewrote the intentionally constructed `HTTP 400: bad`/`HTTP 503: bad` completed diagnostic. The first run failed 2 of 16 tests. The model was amended to retain its already constructed HTTP error and then passed 16/16. A real patch should use a typed result/error discriminator rather than string-prefix detection.

## Bounded patch design — not applied

- Start a single deadline covering fetch and *all* response-body consumption. Register the abort reaction before the next awaited read; recheck `signal.aborted` after acquiring a reader to close the race.
- Prefer `body.getReader()`. Wrap each synchronous `read()` invocation in `Promise.resolve().then(...)` and race it with abort. Count raw `Uint8Array.byteLength` against inclusive byte limits *before* storing chunks. Decode after bounded accumulation; use a fatal decoder if invalid UTF-8 should invalidate diagnostics.
- Separate `readResult = { kind: 'ok', text }`, `{ kind: 'diagnostic_failure', cause }`, and `{ kind: 'deadline' }`; apply HTTP-status mapping only after read settlement. For non-2xx, preserve status on diagnostic failure. For deadline, report timeout by an explicit policy; never infer it merely from a generic AbortError thrown by unrelated code.
- Cancel a stream at most once on deadline/read failure, catching synchronous throws and rejected cancellation without awaiting cancellation. Remove abort listeners and clear timers on every settled path. Use a separately abort-raced fallback for JSON-only/text-only fake responses.
- Preserve the existing success payload's `extractAssistantContent` and `parseJsonObject` contract. Do not parse a truncated 200 JSON document.
- Assert the precise boundary: a diagnostic finishing before the deadline retains status; a stalled read whose abort fires first yields timeout. Add event-order/race tests before source integration.

## Exact test transcript

Command: `node --test docs/release-review/07-fu-cancel-B-status-precedence-DDC9D6.test.mjs`

```text
✔ HTTP 400 completed diagnostic preserves status and text (1.932595ms)
✔ HTTP 400 mid-body stall makes deadline take precedence (9.52343ms)
✔ HTTP 400 byte overflow preserves status without partial detail (0.771577ms)
✔ HTTP 400 invalid UTF-8 preserves status (0.631ms)
✔ HTTP 400 synchronous reader throw preserves status (0.579ms)
✔ HTTP 503 completed diagnostic preserves status and text (0.432855ms)
✔ HTTP 503 mid-body stall makes deadline take precedence (8.561766ms)
✔ HTTP 503 byte overflow preserves status without partial detail (0.619345ms)
✔ HTTP 503 invalid UTF-8 preserves status (0.398575ms)
✔ HTTP 503 synchronous reader throw preserves status (0.633ms)
✔ 200 mid-body stall times out and cancels once (8.485084ms)
✔ 200 byte overflow is a body failure, never HTTP 200 (0.391941ms)
✔ 200 malformed UTF-8 is a decoding failure, never HTTP 200 (0.245915ms)
✔ 200 synchronous reader throw remains a reader failure (0.128701ms)
✔ 200 valid JSON payload remains intact (0.78106ms)
✔ pinned production 503 abort-ignoring text remains pending past deadline (30.920705ms)
ℹ tests 16
ℹ suites 0
ℹ pass 16
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 141.963118
```

Exit: 0. Initial red run: 14 pass, 2 fail (lost diagnostic detail); amended model green.

## Remaining uncertainty

- The model is not production code; 200 native Response JSON consumption and native stream lock/tee semantics are unverified.
- A race at exact timer/read settlement ordering, exotic thenables/getters, synchronous `getReader()` failure, cancellation side effects and a stalled fallback parser need independent isolation.
- The model uses a small illustrative 16-byte default budget and 8 ms deadline, not an approved production limit.
- The error-discrimination logic in the model is illustrative and string-based; production should be typed.
- No live provider, real network, or browser integration was exercised.
