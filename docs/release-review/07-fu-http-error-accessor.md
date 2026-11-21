# DG07 HTTP error accessor follow-up — 2026-11-21

- Canonical OCP: `DIALECTIC-GRID-HTTP-ERROR-20261120-F665B1`
- Follow-up: `DG07-HTTP-ERROR-ACCESSOR-FU-20261120-A3`
- Parent: `DIALECTIC-GRID-DG07-DUAL-FU-GETTER-BOUND-20261120-A-20261120-33F1AA`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e44`
- Boundary: isolated managed worktree, no source/main edits; fake fetch only.

## Provenance

The requested prior evidence `docs/release-review/07-fu-dual-getter-binding.md` is absent at baseline and candidate (`read_workspace_file` returned ENOENT; `git show 7f07e44:<path>` returned fatal path not in tree). Thus prior claims were not assumed.

Independent candidate inspection: `git show 7f07e44:web/analysis.mjs`. The non-OK branch does `detail = excerpt(await response.text(), 240)` in a guarded try/catch, followed by `throw new Error("AI endpoint failed with HTTP " + response?.status + (detail ? ": " + detail : ""))`. It does not use `json()` on non-OK responses.

## Exact commands

1. `git status --short --branch` — clean detached baseline.
2. `git diff --stat 25b4265 7f07e44` — six candidate paths including `web/analysis.mjs`.
3. `git show 7f07e44:web/analysis.mjs` — verified non-OK branch.
4. `git switch --detach 7f07e44` — only isolated worktree.
5. `node --input-type=module -e '<12-case fake-fetch harness>'` — exit 0, 12 observations below. No real transport; every injected fetch returns a synthetic response.

## Observed fake-fetch matrix

| Case | Error message | Getter reads | Other observation |
| --- | --- | ---: | --- |
| plain method | HTTP 503: detail | 0 | text invoked |
| own getter returns method | HTTP 503: detail | 1 | method invoked |
| throwing getter | HTTP 503 | 1 | getter exception swallowed |
| missing text | HTTP 503 | 0 | TypeError swallowed |
| non-function text | HTTP 503 | 0 | TypeError swallowed |
| receiver-sensitive method | HTTP 503: detail | 0 | original receiver preserved |
| proxy get trap, returning method | HTTP 503: detail | 1 | trap invoked once |
| throwing proxy get trap | HTTP 503 | 1 | trap exception swallowed |
| rejected text Promise | HTTP 503 | 0 | rejection swallowed |
| changing getter method | HTTP 503: first | 1 | single-read getter result used |
| json-only response | HTTP 503 | 0 | json() not called |
| locked/body read throws | HTTP 503 | 0 | text() invoked once; error swallowed |

All expected error prefixes appeared. These are exploratory observations, not an asserted complete contract oracle.

## Interpretation and decision

- On non-OK responses, `text` is accessed once (including a Proxy trap); if callable, it is invoked with the response as receiver. A missing/non-callable text property is not handled by a separate JSON fallback.
- **Body consumption:** current behavior reads text when available. The upstream contract has not established whether consuming a failed response is permitted. If preserving body ownership matters, do not call `text()`; choose and document that policy explicitly before implementation.
- The caught getter/text errors are intentionally treated as unavailable diagnostics. An error-detail failure cannot replace the primary HTTP error.
- The detail is appended to the thrown message. Whether arbitrary server-provided detail may cross a user-facing logging or exception boundary needs an independent policy review. The higher-level `analyzeGrid` fallback emits a generic provider failure, but callers invoking `provider.analyze` directly observe the detail.
- Getter-exactly-once assertion applies to the `text` property in the tested non-OK branch, not to arbitrary `response.ok` or `response.status` traps.

## Follow-ups

1. Independently assess HTTP error body ownership and the diagnostic-detail propagation seam using fake fetch only; no implementation edits.
2. Falsify prototype-inherited and descriptor-based `text` getter side effects with call-order tracing.
3. Independently test thenable/microtask rejection and thrown error-detail behavior through `analyzeGrid` fallback without touching byte, timeout, Unicode or normalization policy.

No implementation, network, browser, push, CI, deployment, cleanup or source/main mutation performed.
