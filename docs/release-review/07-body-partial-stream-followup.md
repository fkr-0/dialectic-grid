# DG07-BODY-PARTIAL-STREAM-20261121-B — partial-chunk body abort provenance

## Scope and provenance

- OCP task: `DG07-BODY-PARTIAL-STREAM-20261121-B`
- Catalog prompt: `dialectic-grid-dg07-body-partial-stream-20261121-b`
- Parent OCP: `DG07-EQUAL-ABORT-BODY-20261121-B`
- Worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-bc677b9f`
- Worktree base / tested baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Read-only candidate commit: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Original checkout: `/home/user/code/dialectic-grid`; read only. Candidate source was loaded by `git show <candidate>:web/analysis.mjs`, not from its mutable working tree.
- Runtime: Node.js `v26.13.1`.

Only this report and `tests/07-body-partial-stream-followup.mjs` were created in the isolated worktree. No production source, shared test, dependency, or sibling report was changed.

## Reproduction

Command:

```sh
node --test tests/07-body-partial-stream-followup.mjs
```

Exit: `0` — 6 tests passed, 0 failed, 0 skipped. Final verification rerun duration: 296.575608 ms (Node test-runner); workspace command wall time: 411 ms.

The tests use local `ReadableStream`-backed `Response` objects only. Baseline loads `createOpenAICompatibleProvider` from the pinned-baseline worktree and exercises `response.json()`. Candidate loads the exact pinned candidate module source from its Git object and exercises `response.text()`. Each test observes the rejection from the native body method before the provider catches it. The real-deadline cases let the provider's own `AbortController` and `setTimeout` fire; the local stream responds to that signal using `signal.reason`. No test injects a fake timer or throws a timeout substitute.

## Results

| Case | Body path | Chunks consumed | EOF | `signal.aborted` at body failure | Original body error | Provider rejection |
|---|---|---:|---:|---:|---|---|
| Partial JSON prefix; transport abort before deadline | baseline `json()` | 1 | no | false | `DOMException`, `AbortError`, message `transport reset after prefix`, code 20 | `Error`, `AI endpoint timed out` |
| Partial bytes; transport abort before deadline | candidate `text()` | 1 | no | false | same transport `AbortError` tuple | same provider `Error` tuple |
| Partial JSON prefix; actual provider deadline | baseline `json()` | 1 | no | true | `DOMException`, `AbortError`, message `This operation was aborted`, code 20 | same provider `Error` tuple |
| Partial bytes; actual provider deadline | candidate `text()` | 1 | no | true | same deadline `AbortError` tuple | same provider `Error` tuple |
| UTF-8 code point split over chunks, then transport abort | candidate `text()` | 2 | no | false | `DOMException`, `AbortError`, message `transport reset after prefix`, code 20 | same provider `Error` tuple |
| Complete stream / EOF control | baseline `json()` and candidate `text()` | 1 each | yes | no failure | none | none; equal parsed JSON result |

### Exact consumed prefixes

For the one-chunk partial JSON cases, the consumed bytes are exactly:

- UTF-8: `{"choices":[{"message":{"content":"incomplete`
- Hex: `7b2263686f69636573223a5b7b226d657373616765223a7b22636f6e74656e74223a22696e636f6d706c657465`

For the two-chunk UTF-8 case, the byte sequence ends in `c3 a9`; the first chunk ends in `c3` and the second begins in `a9`. The consumed combined prefix decodes to a terminal `café`, demonstrating that splitting the multibyte code point across chunks does not itself create a decoding error before the subsequent transport abort.

The EOF control consumed the complete JSON response bytes, closed the stream, and returned the same parsed object through both body paths.

## Interpretation

**Partial delivery does not change the original body AbortError provenance.** In both baseline `response.json()` and candidate `response.text()`, the body read rejects with the original `DOMException` named `AbortError` after one or more chunks have been consumed. Partial delivery does not turn that body failure into a parse error or a different exception class.

The distinction between a pre-deadline transport abort and an actual deadline abort is observable at the body boundary through `signal.aborted` and the originating DOMException message. It is not retained in the provider rejection: the provider catch at baseline `web/analysis.mjs:629-631` and candidate `web/analysis.mjs:643-645` maps every body `AbortError` to the same ordinary `Error("AI endpoint timed out")`, regardless of whether its own signal aborted. Thus an early transport abort is also reported as a timeout at this provider boundary.

Candidate body-path change is at `web/analysis.mjs:638-642`: standard responses with `text()` use that method; the `json()` branch is only the compatibility fallback for injected transports lacking `text()`. This test does not exercise that fallback because a standard Fetch `Response` has `text()`.

Candidate `analyzeGrid()` then sees the provider's ordinary `Error`, not an `AbortError`; its catch at `web/analysis.mjs:529-533` therefore follows the generic “invalid response or connection failure” label rather than its `AbortError` timeout label. This report records that adjacent consequence but does not test or claim ownership of the analyzeGrid classifier seam, which is reserved for the sibling lane.

## Source and module hashes

| Source | SHA-256 |
|---|---|
| Baseline `web/analysis.mjs` at `25b4265de3afcd0847f22a4fe389b73e6662857a` | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| Candidate `web/analysis.mjs` at `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |
| Candidate `tests/web_analysis_release.mjs` | `c0d8b0373ad2419a2f35deebf3e32456868b48190ce745d2b0841a4ac68ad2a3` |
| New `tests/07-body-partial-stream-followup.mjs` | `c305ce141df005f851bc9f38cb228d677135533ea20f9599f8be14d67c78d7c7` |

The baseline does not contain `tests/web_analysis_release.mjs` (the baseline lookup is absent; its empty-stream SHA would not represent a source file).

## Campaign follow-ups (prepared, not dispatched)

Three distinct follow-up prompts were prepared as standalone Markdown files outside the repository worktree. Each contains the complete mandatory recursive delegation contract and the complete special campaign rule verbatim, plus narrower ownership, acceptance criteria, evidence requirements and exact output paths:

| Suggested OCP task | Narrow ownership | Prompt file | SHA-256 |
|---|---|---|---|
| `DG07-BODY-UTF8-INCOMPLETE-ABORT-20261121-C` | Incomplete UTF-8 scalar at abort boundary | `/tmp/dg07-body-partial-stream-followups-20261121/DG07-BODY-UTF8-INCOMPLETE-ABORT-20261121-C.md` | `8ff8627dfbf9c233aa3c69c04722adc2e2b3ccd1c5109f676af2914015f47184` |
| `DG07-BODY-JSONONLY-FALLBACK-20261121-D` | Candidate JSON-only injected-transport fallback | `/tmp/dg07-body-partial-stream-followups-20261121/DG07-BODY-JSONONLY-FALLBACK-20261121-D.md` | `51e15fb85e9a560ff5344f5abd532c9dafcb1f9751a076255c46f53b55447bf4` |
| `DG07-BODY-NONOK-PARTIAL-ABORT-20261121-E` | Non-2xx diagnostic body abort/error precedence | `/tmp/dg07-body-partial-stream-followups-20261121/DG07-BODY-NONOK-PARTIAL-ABORT-20261121-E.md` | `4f8261fa4608f2a286511e75f5d8cf4ba4223734cc7376f2ee7e6bae2c85664e` |

**Dispatch blocker:** the currently exposed authenticated project tools include catalog read/search and OCP task creation/transition, but expose neither catalog prompt publication nor `ocp_task_dispatch`. The fleet contract requires dedicated OCP tools for dispatch and forbids workspace-shell dispatch workarounds. Since task creation requires an already published catalog `promptId`, these three prompts were not dispatched and no draft tasks were fabricated. The three executable prompts are retained above for a canonical operator with the required dispatch capability.

## Limitations and ownership boundary

- This is a deterministic host-local stream-boundary test, not a live network/fetch integration test.
- It deliberately does not infer or test stream cancellation callbacks, reader-lock acquisition/release, or cancellation lifecycle; those belong to the sibling lane.
- It does not test `analyzeGrid()` classifier behavior, fetch-stage cancellation, or the JSON-only injected-transport fallback.
- No claim is made about browser-engine-specific behavior beyond Node.js `v26.13.1`.
- No network, browser, device, CI, deployment, or external service was used.

