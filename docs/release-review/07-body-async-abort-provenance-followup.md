# DG07 async body rejection provenance — follow-up B

## Identity and boundaries

- **OCP task:** `DG07-BODY-ASYNC-ABORT-PROVENANCE-20261121-B`
- **Parent OCP:** `DG07-BODY-METHOD-SELECTION-20261121-C`
- **Pinned baseline:** `25b4265de3afcd0847f22a4fe389b73e6662857a`
- **Pinned candidate (read-only Git object):** `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- **Exclusive scope:** asynchronous rejection of selected candidate body methods before the configured deadline; no fetch/transport, `analyzeGrid` classifier, synchronous getter/method AbortError, or timer-deadline test.
- **Safety:** HOST ONLY. Test and report only. Original checkout and candidate commit were not modified. No network, browser, device, CI, deploy, commit, push, tag, or legacy `next.md`.

## Pinned implementation provenance

Both modules are loaded by the test from `git show <commit>:web/analysis.mjs`, copied to a temporary directory, SHA-256 verified before dynamic import, and removed after import.

| Snapshot | Git source ref | Git blob | SHA-256 |
|---|---|---|---|
| Baseline | `25b4265de3afcd0847f22a4fe389b73e6662857a:web/analysis.mjs` | `3228405b25d9bbe0636f3b2f2f5efc4de7170527` | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| Candidate | `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5:web/analysis.mjs` | `2b30ee922a0a4b62cb875a451e81171bde2c0075` | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |

Candidate mapping branch: `web/analysis.mjs:639` selects `text()` when callable, otherwise `json()`; `web/analysis.mjs:643–645` maps any error whose `name` equals `AbortError` to a fresh `Error("AI endpoint timed out")`. Baseline directly consumes `json()` at `web/analysis.mjs:627` and applies the same error-name mapping at `web/analysis.mjs:629–631`.

## Deterministic probe design

The injected fetch adapter returns an `ok: true` response double. Each body method returns a Promise whose rejection is scheduled by `queueMicrotask`; no elapsed-time race is used. The provider timeout is set to 60 seconds and the Promise rejection is observed immediately. Each test records:

- method-property getter counts separately from method-call counts;
- the actual AbortSignal state both at queued rejection and after provider settlement;
- the queued rejection source;
- original and final `name` / `message` / constructor tuples;
- whether the provider preserved the original Error object reference.

The test does not recreate the parent's timer-deadline case. The decisive distinction in this fixture is `signal.aborted === false` at the actual rejection point.

## Results

Node: `v26.13.1`

Exact command:

```sh
node --test tests/07-body-async-abort-provenance-followup.mjs
```

Exit: **0** — 5 tests passed, 0 failed.

| Case | Property gets (text/json) | Calls (text/json) | Signal aborted at rejection / after | Rejection source | Original error tuple | Final provider error tuple |
|---|---:|---:|---|---|---|---|
| Candidate selected `text()`, async AbortError | 2 / 0 | 1 / 0 | false / false | queued microtask in `text()` | `AbortError / "synthetic text stream abort" / Error` | `Error / "AI endpoint timed out" / Error` |
| Candidate JSON fallback, async AbortError | 1 / 1 | 0 / 1 | false / false | queued microtask in `json()` | `AbortError / "synthetic fallback JSON abort" / Error` | `Error / "AI endpoint timed out" / Error` |
| Baseline `json()`, async AbortError control | 0 / 1 | 0 / 1 | false / false | queued microtask in `json()` | `AbortError / "baseline synthetic JSON abort" / Error` | `Error / "AI endpoint timed out" / Error` |
| Candidate `text()`, async TypeError control | 2 / 0 | 1 / 0 | false / false | queued microtask in `text()` | `TypeError / "synthetic body decoder failure" / TypeError` | same tuple; same object reference |

The candidate text path reads the `text` property twice but invokes the selected method once. The fallback path reads `text` once (to detect that it is not callable), then reads and calls `json` once. The baseline JSON path reads and calls `json` once.

## Finding

**Yes. Error-name-only mapping misclassifies asynchronous pre-deadline body rejections too.** Both candidate body routes produced a queued `AbortError` while the provider's real signal remained un-aborted, yet both were normalized to the same timeout message as a genuine timer abort. The baseline JSON control exhibits the same mapping.

This is a provenance error, not merely a wording issue: the mapping discards the original error name/message and replaces it with a timeout diagnosis even though the AbortSignal had not fired. The TypeError control confirms that non-AbortError asynchronous body failures pass through unchanged, including original object identity.

The parent's timer-deadline pending case remains separate evidence: that case exercises an actual deadline abort (signal-aborted), whereas every asynchronous pre-deadline case here records `signal.aborted === false`. No wall-clock deadline test was duplicated.

## Files and verification

- Test: `tests/07-body-async-abort-provenance-followup.mjs` — SHA-256 `4d9b59768d11f030d65052b5dc2d760bb2f94e847b554c4de87e22aa3d706bff`
- Report: `docs/release-review/07-body-async-abort-provenance-followup.md`
- No production source, shared tests, or sibling reports were changed.
- Working tree is a managed worktree at the pinned baseline. Original checkout was already dirty before this work and was left untouched.

## Residual work

The name-only mapping should be corrected in a separately scoped implementation task using trustworthy cancellation provenance (for example, the controller's actual aborted state), while preserving the original body error when the signal is not aborted. The sibling error-taxonomy task should be integrated before selecting the final policy. The observed two-read `text` accessor has a separately catalogued sibling task and was not duplicated here. HTTP non-OK diagnostic-body rejection, late non-AbortError rejection after deadline, and AbortSignal reason semantics are distinct follow-up investigations; their uniquely identified prompt drafts are saved in the operator workspace (paths listed below), but have not been dispatched.

### Operator campaign dispatch status

Three standalone, unique follow-up prompt files were preserved in `/home/user/code/chatgpt-tooling/prompts/`:

- `20261121-dg07-nonok-body-async-abort-provenance-c.md` — non-OK diagnostic-body rejection handling
- `20261121-dg07-body-late-nonabort-precedence-a.md` — late non-AbortError after deadline
- `20261121-dg07-abortsignal-reason-provenance-a.md` — AbortSignal reason provenance oracle

Dispatch could not be completed through the available canonical MCP surface: this session exposes OCP catalog read/compose, task read/create/transition and task-set tools, but no catalog prompt publish/create or OCP task-dispatch tool. Exact prompt-ID lookups returned “Prompt … not found” for all three drafts. The OCP task-list read also rejected the current task as belonging to a different project from this isolated worktree. No promptless OCP tasks were created and no shell/browser fallback was used. The three drafts are therefore preserved, not claimed as queued or dispatched.
