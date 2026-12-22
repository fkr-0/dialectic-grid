# DG07 body method selection follow-up

**Task:** `DG07-BODY-METHOD-SELECTION-20261121-C`  
**Parent:** `DG07-EQUAL-ABORT-BODY-20261121-B`  
**Scope:** candidate response-body method selection and JSON compatibility fallback only. Host-only; no production source edits.

## Pinned provenance

| Role | Commit | Module | SHA-256 of module bytes |
|---|---|---|---|
| Baseline | `25b4265de3afcd0847f22a4fe389b73e6662857a` | `web/analysis.mjs` | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| Candidate | `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` | `web/analysis.mjs` | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |

The test imports both pinned module versions from Git objects into unique temporary directories; it does not import the baseline worktree's active module or write either source file.

### Source references

- Candidate method selection and conversion: `web/analysis.mjs` lines 638–645 at `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.
  - Line 639: `typeof response.text === "function" ? await response.text() : JSON.stringify(await response.json())`.
  - Lines 643–645: all caught `AbortError` values are replaced with `Error("AI endpoint timed out")`, without checking `controller.signal.aborted`.
- Baseline JSON-only body resolution and error mapping: `web/analysis.mjs` lines 627–632 at `25b4265de3afcd0847f22a4fe389b73e6662857a`.
  - Line 627 unconditionally evaluates `await response.json()`; lines 629–631 map any caught `AbortError` to the same timeout error.

## Exact compatibility contract

For successful HTTP responses, the candidate first evaluates the `text` property and chooses the text path only when the retrieved value has type `function`. If that condition is false (missing, `undefined`, null, or any other non-function value), it evaluates and awaits `response.json()`, then serializes that value with `JSON.stringify`. The candidate therefore preserves JSON-only injected transports.

The candidate does **not** restrict `text` to an own property: inherited callable methods are selected. A callable text method is resolved twice by the expression: once by `typeof response.text`, then again by `response.text()`. Thus an accessor is invoked twice on the successful callable path; a stateful getter may return different values or throw on the second read. The fallback's `json` property is read once and its function called once.

The baseline has a different contract: it does not resolve `text` at all for successful responses and always evaluates `response.json()`. A response exposing both methods is consequently JSON-selected in the baseline and text-selected in the candidate.

## Deterministic host test observations

Each method-property access is counted independently from function invocation. `originalError` is captured inside the shaped response getter/method before control reaches the provider catch; `finalError` is the error observed after provider handling. Error tuples are `[name, message]`.

| Case / branch | text gets | json gets | text calls | json calls | signal.aborted | Original error tuple | Final error tuple |
|---|---:|---:|---:|---:|---|---|---|
| Candidate: text absent → JSON fallback → success | 1 | 1 | 0 | 1 | false | none | none |
| Candidate: text is a string → JSON fallback → success | 1 | 1 | 0 | 1 | false | none | none |
| Candidate: inherited callable text → text success | 2 | 0 | 1 | 0 | false | none | none |
| Candidate: text getter throws before deadline | 1 | 0 | 0 | 0 | false | `[AbortError, "getter AbortError before deadline"]` | `[Error, "AI endpoint timed out"]` |
| Candidate: callable text throws synchronously before deadline | 2 | 0 | 1 | 0 | false | `[AbortError, "text call AbortError before deadline"]` | `[Error, "AI endpoint timed out"]` |
| Candidate: selected text remains pending until timer abort | 2 | 0 | 1 | 0 | true | `[AbortError, "deadline-triggered AbortError"]` | `[Error, "AI endpoint timed out"]` |
| Baseline: text and json callable → unconditional JSON success | 0 | 1 | 0 | 1 | false | none | none |

### Finding: accessor-time AbortError is misclassified

**Yes.** The accessor-backed pre-deadline case throws while evaluating `typeof response.text`; it has not called either body method, and the real deadline signal remains un-aborted. Nevertheless, the outer catch maps the getter's `AbortError` to the timeout message. The synchronous `text()` throw has the same misclassification. The real pending-read case proves the timeout mapping also occurs for the genuine deadline path, where the signal is aborted.

This is a provenance/classification issue, not a failure to reach the intended method-selection branch. The selected body methods and fallback paths behave as recorded. Since the catch has no signal-state or timer-origin check, the final timeout message alone cannot distinguish a genuine deadline from a user-supplied response object's accessor/method throwing an error named `AbortError`.

## Test execution

- Worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-61d2565a`
- Worktree base / HEAD before additions: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Node: `v26.13.1`
- Command: `node --test tests/07-body-method-selection-followup.mjs`
- Result: exit **0**, **8 tests**, **8 passed**, **0 failed**, **0 cancelled**, **0 skipped**. Node TAP duration reported: `136.612064 ms`.
- The eighth test is the evidence-summary assertion; the seven preceding tests cover every requested method-selection and provenance case.

## Scope and limitations

Only `tests/07-body-method-selection-followup.mjs` and this report were added to the isolated worktree. No production code, shared tests, sibling reports, original checkout, or pinned candidate files were changed. No network, browser, device, CI, deployment, commit, push, tag, or legacy `next.md` operation was performed.

No independent child operation field was required: all requested method-selection and error-provenance branches fit in this bounded test lane. The separate campaign dispatch requirement is handled as an operator-dispatch follow-up and its actual capability/blocker is reported in the task checkpoint/final receipt.
