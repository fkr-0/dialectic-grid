# DG07 body reader lifecycle — native WHATWG Response evidence

- **Task:** `DG07-BODY-READER-LIFECYCLE-20261121-A`
- **Parent:** `DG07-EQUAL-ABORT-BODY-20261121-B`
- **Worktree:** `/home/user/.ws-bridge/worktrees/dialectic-grid-cf35fedc`
- **Pinned baseline:** `25b4265de3afcd0847f22a4fe389b73e6662857a`
- **Pinned candidate (read-only):** `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- **Runtime:** `v26.13.1`
- **Test command:** `node --test tests/07-body-reader-lifecycle-followup.mjs`
- **Exit:** `0` — 6 tests, 6 passed, 0 failed

## Scope and method

The follow-up uses Node's native WHATWG `Response` and `ReadableStream` constructors with a deterministic local stream source. It does not call `fetch`, open a socket, or access the network. The provider's injected `fetchImpl` is only an adapter that returns the local native `Response`.

The test imports the immutable `web/analysis.mjs` blobs directly from Git objects using `git show`, then evaluates them through data URLs. Thus the baseline and candidate behavior are tested without copying or editing production source in the worktree.

| Version | Reader exercised | Git SHA | SHA-256 of module bytes |
|---|---|---|---|
| Baseline | native `response.json()` | `25b4265de3afcd0847f22a4fe389b73e6662857a` | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| Candidate | native `response.text()` | `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |

The test asserts method selection explicitly: candidate calls `text()` once and `json()` zero times; baseline calls `json()` once and `text()` zero times.

## Results

Six deterministic tests passed: pre-deadline stream error, provider deadline abort, and successful full consumption for each pinned implementation.

### Original and provider error tuples

| Scenario | Original stream error tuple `[name, message]` | Provider signal at error | Provider error tuple `[name, message]` |
|---|---|---:|---|
| Source/transport-origin error before deadline | `["AbortError", "local stream transport reset"]` | `false` | `["Error", "AI endpoint timed out"]` |
| Actual provider deadline abort | `["AbortError", "This operation was aborted"]` | `true` | `["Error", "AI endpoint timed out"]` |

This result is identical for candidate `Response.text()` and baseline `Response.json()`. The two original causes are distinguishable at the source boundary by inspecting `signal.aborted`, but the provider's public error tuple collapses both into the same timeout error.

### Body and stream lifecycle observations

| Observation | Before consumption | At stream pull / error | After settlement |
|---|---|---|---|
| `bodyUsed` | `false` | `true` | `true` |
| `response.body.locked` | `false` | `true` | `true` |

The successful control consumed the complete JSON body and returned `{ "summary": "native Response consumed" }`. It also left `bodyUsed === true` and `response.body.locked === true` after settlement. The rejected reads likewise left the body disturbed and locked after the provider promise settled.

**Reader-release finding:** on this Node v26.13.1 runtime, neither built-in body consumer released the stream lock after completion or rejection. This is an observed Node implementation behavior for these native Response instances, not a claim that every WHATWG implementation or browser behaves identically. The test records the state rather than assuming automatic release.

### Underlying cancellation callback

The local underlying source's `cancel(reason)` callback was not invoked in any scenario:

- pre-deadline `controller.error(AbortError)`: no cancel callback;
- provider signal abort followed by `controller.error(signal.reason)`: no cancel callback;
- successful full consumption: no cancel callback.

An errored stream must not be described as cancelled merely because a body consumer rejected. The test's signal handler errors the local stream; it does not call `ReadableStream.cancel()`. The observations therefore establish that the actual source `cancel()` callback did not run under this setup.

## Interpretation

**Body-level false-timeout ambiguity remains with the native reader.** A local stream can fail with `AbortError` while the provider signal is still not aborted, and both baseline and candidate still translate that into the exact same `AI endpoint timed out` provider error as a real provider deadline. Native Response consumption does not itself solve the classification ambiguity. The catch branch currently classifies solely by `error?.name === "AbortError"`.

This is specifically a WHATWG Response/ReadableStream consumer experiment, not transport evidence. The untested native-fetch edge is **Node's built-in `fetch` / Undici transport behavior when a real response body encounters a socket reset, premature connection close, or concurrent AbortSignal deadline**—including which error name/reason reaches `text()`/`json()`, whether the fetch signal is already aborted at rejection, and what Undici does to the underlying transport. No native fetch call, loopback server, or network I/O was performed here.

## Source references

- Candidate body reader and name-only AbortError mapping: `web/analysis.mjs` lines 638–645 at candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.
- Baseline body reader: `web/analysis.mjs` line 627 at baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Lifecycle test and evidence emitter: `tests/07-body-reader-lifecycle-followup.mjs`.
- Prior provider review context: `docs/release-review/07-web-analysis.md` at candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`, which notes that the prior implementation had no streaming enforcement.

## Change boundary

Only these task artifacts were created or modified in the isolated worktree:

- `tests/07-body-reader-lifecycle-followup.mjs`
- `docs/release-review/07-body-reader-lifecycle-followup.md`

No production source, shared tests, sibling reports, original checkout, or pinned candidate objects were modified. No commit, push, tag, CI, deploy, network, browser, or device operation was performed.
