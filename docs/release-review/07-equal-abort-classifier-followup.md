# DG07 equal-abort classifier follow-up

## Result

**Candidate behavior verified; provenance defect confirmed.**

Five deterministic host-only Node tests pass against the pinned candidate module. The candidate preserves a complete local analysis report when provider analysis rejects, sets `semanticProvider` to `null`, falls back to `engine.mode = "local"`, and supplies these exact `providerError` strings:

- Direct arbitrary-provider `AbortError`: `Remote analysis unavailable; local results preserved (timeout).`
- Typed `TimeoutError` (`code: "ETIMEDOUT"`): `Remote analysis unavailable; local results preserved (invalid response or connection failure).`
- Ordinary network `Error`: `Remote analysis unavailable; local results preserved (invalid response or connection failure).`
- OpenAI-compatible wrapper real deadline abort: `Remote analysis unavailable; local results preserved (invalid response or connection failure).`
- OpenAI-compatible wrapper transport abort before deadline: `Remote analysis unavailable; local results preserved (invalid response or connection failure).`

The last two failures are indistinguishable at the `analyzeGrid()` boundary: both arrive as `Error("AI endpoint timed out")`, despite different origins. The real-deadline case has `signal.aborted === true`; the transport-origin abort has `signal.aborted === false`.

**Conclusion: a classifier-only change cannot correctly resolve the wrapper ambiguity.** Provider-side provenance must be preserved first. The current direct-provider rule is also unsound: `name === "AbortError"` means cancellation/abort semantics, not proof that this provider's deadline fired.

## Pinned inputs and execution

| Item | Value |
|---|---|
| Repository | `dialectic-grid` |
| Worktree | `/home/user/.ws-bridge/worktrees/dialectic-grid-ee3a4ffd` |
| Baseline | `25b4265de3afcd0847f22a4fe389b73e6662857a` |
| Candidate (read-only via `git show`) | `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` |
| Baseline `web/analysis.mjs` SHA-256 | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| Candidate `web/analysis.mjs` SHA-256 | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |
| Node | `v26.13.1` |
| Command | `node --test tests/07-equal-abort-classifier-followup.mjs` |
| Test result | exit `0`; 5 tests, 5 passed, 0 failed |
| Candidate extraction | `git show 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5:web/analysis.mjs` |
| Module pin assertion | test computes SHA-256 and asserts the exact candidate hash before import |

The test imports the exact candidate `web/analysis.mjs` extracted from Git into a temporary directory; it does not change the worktree source. Test fixtures are injected local providers and an injected deterministic `fetchImpl`. No network/browser/device activity was used.

## Source evidence

Candidate `web/analysis.mjs`:

- **482–523** — local report is assembled before remote analysis, with `semanticProvider: null`, local cells, totals and summary.
- **525–534** — provider analysis/sanitization is caught; failure nulls the semantic result, stores `providerError`, and forces local mode.
- **531–533** — only `error?.name === "AbortError"` is mapped to the timeout string; every other error is mapped to generic invalid-response/connection failure.
- **600** — timeout bound is validated (1–120000 ms).
- **607–608** — wrapper creates an `AbortController` and a timer whose callback calls `controller.abort()`.
- **643–645** — every caught `AbortError` is replaced with a new ordinary `Error("AI endpoint timed out")`; the original cause and timer provenance are discarded.
- **647–648** — timer is cleared in `finally`.

Pinned baseline `web/analysis.mjs`:

- **520–524** — `analyzeGrid()` has no catch around provider analysis; a provider rejection escapes instead of returning the local fallback report.
- **629–634** — baseline wrapper already converts all `AbortError` values to the same untyped `Error("AI endpoint timed out")`, without checking whether its timer fired.

The candidate adds the fallback catch at 525–534, but retains the wrapper's lossy conversion. This creates the currently observed integration seam defect.

## Exact observed error evidence

All error objects below are the actual injected/rejected objects or the exact wrapper rejection object captured by the tests. The report's `providerError` value is asserted byte-for-byte.

| Scenario | Error observed at `analyzeGrid()` boundary | `signal.aborted` | Exact `providerError` |
|---|---|---:|---|
| Direct custom provider, no timer | `{name:"AbortError", message:"transport aborted"}` | n/a | `Remote analysis unavailable; local results preserved (timeout).` |
| Custom typed timeout, no wrapper timer | `{name:"TimeoutError", message:"provider deadline elapsed", code:"ETIMEDOUT"}` | n/a | `Remote analysis unavailable; local results preserved (invalid response or connection failure).` |
| Ordinary network failure | `{name:"Error", message:"ECONNRESET: socket hang up"}` | n/a | `Remote analysis unavailable; local results preserved (invalid response or connection failure).` |
| Wrapper deadline: inner → boundary | `AbortError("deadline caused abort")` → `Error("AI endpoint timed out")` | `true` | `Remote analysis unavailable; local results preserved (invalid response or connection failure).` |
| Wrapper transport abort: inner → boundary | `AbortError("upstream transport cancelled")` → `Error("AI endpoint timed out")` | `false` | `Remote analysis unavailable; local results preserved (invalid response or connection failure).` |

The two wrapper cases have byte-for-byte equivalent boundary error name and message. The only distinction observed by the test harness is the signal state captured before the wrapper discards provenance; `analyzeGrid()` cannot read that private controller state.

## Local fallback invariants

Every failure case asserts:

- `report.engine.mode === "local"`;
- `report.semanticProvider === null`;
- exact `report.providerError` text for its case;
- fixed `generatedAt`, grid title and revision retained;
- one populated cell remains in `totals` and `cells`;
- the cell coordinate, cell structure and non-empty local summary remain available.

## Baseline comparison

The baseline integration behaves differently in one important way: provider errors reject `analyzeGrid()` because there is no integration catch at lines 520–524. The baseline therefore does not return a local report on these failures. The candidate's local-fallback change is beneficial and is verified here. Baseline wrapper behavior is not safer for provenance: lines 629–634 also transform every AbortError without a deadline check.

## Minimal typed timeout/cancellation contract

Do not infer deadline provenance from `error.name`, `error.message`, or a transport's generic abort code. The wrapper is the only layer that can prove its own timer fired.

Minimum provider-side contract:

1. Make the deadline callback own a unique typed rejection (for example `AIProviderDeadlineError` with code `ERR_AI_PROVIDER_DEADLINE`) and race that deadline promise against the complete provider operation. The callback may also abort its controller, but the timer-owned promise—not the resulting generic AbortError—is the source of deadline classification.
2. Preserve non-deadline `AbortError` unchanged (or translate it to a distinct typed cancellation such as `ERR_AI_PROVIDER_CANCELLED`); never relabel it as a timeout.
3. Keep ordinary `Error` transport failures distinct from both cancellation and deadline expiry. Preserve an original error as `cause` where translation is needed.
4. `analyzeGrid()` may map only the explicit typed-deadline contract marker to the timeout category. Unknown names/codes remain generic; cancellation is not deadline expiry. Test marker forgery/cross-provider behavior before treating untrusted provider codes as authoritative.
5. Clear the timer in `finally` regardless of which side of the race wins.

This requires a provider-wrapper change plus a classifier change. A classifier-only branch cannot recover information already erased by the wrapper, and treating the wrapper's current message as a timeout would incorrectly classify the non-deadline transport AbortError.

## Acceptance and scope

- Five deterministic tests: direct custom `AbortError`, custom typed timeout, ordinary network failure, real wrapper deadline, and non-deadline wrapper transport abort.
- No production source, shared test, or sibling report was modified.
- No commit, push, tag, CI, deploy, legacy `next.md`, network, browser or device activity.
- The isolated worktree is rooted at the requested baseline. The candidate is read-only and read through `git show`.
- The test file is `tests/07-equal-abort-classifier-followup.mjs`; this report is `docs/release-review/07-equal-abort-classifier-followup.md`.

## Follow-up dispatch status

Three distinct, executable follow-up prompt files were preserved under `.ws-bridge/operator-prompts/`. Dispatch was fail-closed: the available authenticated MCP OCP tool inventory exposes `ocp_prompt_catalog` for read/search, `ocp_prompt_compose` for deterministic composition, `ocp_task_create` requiring an existing `promptId`, and `ocp_task_transition`; it exposes neither catalog prompt create/publish nor `ocp_task_dispatch`. The fleet playbook explicitly requires dedicated OCP MCP tools for task operations and forbids shelling out for dispatch/status. No alternate transport or manual browser send was attempted. The three unique prompt bodies remain ready for the canonical operator.

The follow-ups own separate seams:
1. wrapper deadline marker and cancellation provenance;
2. arbitrary-provider typed timeout/cancellation classification contract;
3. exact failure reporting across JSON/Markdown/export consumers, without re-testing fetch or response-body paths.

## Main task evidence

- OCP task: `DG07-EQUAL-ABORT-CLASSIFIER-20261121-C`
- Dispatch attempt: `430b90f546714dcbad4bb66fb909071d`
- OCP task state observed at the authenticated original project workspace: `running`
- Artifact references: `tests/07-equal-abort-classifier-followup.mjs`, `docs/release-review/07-equal-abort-classifier-followup.md`, and the three `.ws-bridge/operator-prompts/DG07-EQUAL-ABORT-*-20261121-*.md` prompts.
