# DG07 equal abort: response-body provenance follow-up

**OCP task:** `DG07-EQUAL-ABORT-BODY-20261121-B`  
**Dispatch attempt:** `240b9d09313b4ca3b271c72bc858ab22`  
**Scope:** response-body consumption only; fetch-stage and `analyzeGrid()` classifier ownership remain with sibling lanes.

## Result

Six deterministic host-only Node tests pass.

The provider's body-consumption catch currently treats every `AbortError` as a timeout, without checking whether its own deadline signal fired. A body-origin `AbortError` before the deadline (recorded with `signal.aborted === false`) is therefore rewritten to the exact same provider error as the true deadline case:

```js
{ name: "Error", message: "AI endpoint timed out" }
```

This is true for candidate `response.text()`, candidate's json-only compatibility fallback, and baseline `response.json()`. Thus **body-origin cancellation is confused with timeout at the provider boundary in both pinned versions**. The original body `AbortError` name/message is discarded by the wrapper.

The candidate's outer `analyzeGrid()` reporting classifier is intentionally not evaluated here; that is the separate classifier lane. This report makes no claim about its final `providerError` string.

## Provenance pins

| Item | Value |
|---|---|
| Baseline commit | `25b4265de3afcd0847f22a4fe389b73e6662857a` |
| Candidate commit (read-only) | `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` |
| Baseline `web/analysis.mjs` SHA-256 | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| Candidate `web/analysis.mjs` SHA-256 | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |
| Test artifact SHA-256 | `432c3dbcf422deb1c08d1d9f2f049085625edfe3a82b2a5b858613e35cf95efe` |
| Node | `v26.13.1` |

The test imports baseline `web/analysis.mjs` from the clean baseline worktree and loads candidate `web/analysis.mjs` read-only through `git show <candidate>:web/analysis.mjs` into a data URL. No candidate files are written or modified.

## Exact body paths and observations

All response fixtures are successful (`ok: true`, `status: 200`) and `fetchImpl` returned the response before body consumption began (`fetchResolved: true`). The `bodyError` tuple is the original rejection at the body-consumer boundary; `error` is the tuple observed after the provider catch.

| Case | Body path reached | Original body error tuple | `signal.aborted` at body rejection / after catch | Provider error tuple |
|---|---|---|---|---|
| Candidate transport abort | `response.text()` once; `json()` 0 | `{name:"AbortError", message:"body transport cancelled"}` | `false / false` | `{name:"Error", message:"AI endpoint timed out"}` |
| Candidate timer abort | `response.text()` once; `json()` 0 | `{name:"AbortError", message:"body read rejected after deadline abort"}` | `true / true` | `{name:"Error", message:"AI endpoint timed out"}` |
| Candidate json-only fallback transport abort | `response.text` absent; `response.json()` once | `{name:"AbortError", message:"body transport cancelled"}` | `false / false` | `{name:"Error", message:"AI endpoint timed out"}` |
| Baseline transport abort | `response.json()` once | `{name:"AbortError", message:"body transport cancelled"}` | `false / false` | `{name:"Error", message:"AI endpoint timed out"}` |
| Baseline timer abort | `response.json()` once | `{name:"AbortError", message:"body read rejected after deadline abort"}` | `true / true` | `{name:"Error", message:"AI endpoint timed out"}` |
| Candidate non-AbortError control | `response.text()` once | `{name:"TypeError", message:"body stream reset"}` | `false / false` | `{name:"TypeError", message:"body stream reset"}` |

The timer cases use a real `AbortController` and the provider's actual `setTimeout` deadline (25 ms); the pending body consumer waits on the signal's `abort` event and then rejects. The transport cases reject immediately from the body consumer before the deadline. The non-AbortError control confirms an unrelated body failure is not rewritten to the timeout message.

## Source references

- **Baseline:** `web/analysis.mjs:597-598` creates the controller/deadline; `web/analysis.mjs:627-631` consumes `response.json()` and rewrites any caught `AbortError` to `Error("AI endpoint timed out")`.
- **Candidate:** `web/analysis.mjs:607-608` creates the controller/deadline; `web/analysis.mjs:638-642` selects `response.text()` or the `json()` compatibility fallback and parses the raw payload; `web/analysis.mjs:643-645` unconditionally rewrites any caught `AbortError` to the timeout error.
- The successful-header branch is reached before each fixture body consumer is invoked. No fetch-stage error is injected by this suite.

## Narrowest regression contract

After fetch resolves with a successful response, body-consumption errors must retain their provenance:

1. Only an `AbortError` observed while this provider's deadline signal is already aborted may be normalized to a timeout.
2. An `AbortError` from `response.text()` or `response.json()` while `signal.aborted === false` must remain a body/transport-origin rejection; it must not be labelled as a timeout.
3. A non-`AbortError` body rejection must preserve its original type and message.
4. Apply the same provenance rule to the candidate's text reader and its json-only compatibility fallback, and to the baseline json reader.

## Remaining unknowns

This harness uses response-like objects with deterministic body-consumer promises. It does **not** qualify native `Response` / WHATWG `ReadableStream` reader lifecycle: partial-byte delivery, UTF-8 decoding failure, stream lock state, `reader.cancel()`, backpressure, native body cancellation and whether the underlying transport releases resources after abort remain unknown. It also does not model a real fetch implementation wiring its AbortController to the response stream. A separate reader-lifecycle test is warranted; no production conclusion is made about those edges.

## Reproduction

```sh
node --version
# v26.13.1
node --test tests/07-equal-abort-body-followup.mjs
# exit 0; 6 tests, 6 passed, 0 failed
```

Focused output showed all six tests passing (duration 126.846 ms, test runner; command wall time 199 ms). The test suite emits a diagnostic JSON line for each case so the original body tuple, provider tuple, reached method and signal state are independently inspectable.
