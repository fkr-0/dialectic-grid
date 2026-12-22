# DG07-EQUAL-ABORT-FETCH-20261121-A — fetch-stage abort provenance

**Scope:** createOpenAICompatibleProvider() fetch-stage rejection only. Response-body consumption and the analyzeGrid() classifier are sibling-owned and were not exercised here.

## Result

**Finding: both commits conflate transport cancellation with timeout.**

Both pinned commits classify any caught error whose name is "AbortError" as "AI endpoint timed out", without checking whether this provider's deadline actually fired. The injected transport-origin AbortError arrives while signal.aborted === false, but is rewritten identically to the real deadline-triggered AbortError, which arrives with signal.aborted === true. Neither commit distinguishes caller/transport cancellation from the provider deadline.

## Pinned source provenance

| Revision | Worktree | web/analysis.mjs SHA-256 | Fetch-stage lines |
|---|---|---|---|
| Baseline 25b4265de3afcd0847f22a4fe389b73e6662857a | /home/user/.ws-bridge/worktrees/dialectic-grid-4c18d92e | 9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c | controller/timer 596–597; fetch 601; unconditional AbortError rewrite 629–631 |
| Candidate 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5 | /home/user/.ws-bridge/worktrees/dialectic-grid-3ba7a162 | 3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9 | controller/timer 607–608; fetch 612; unconditional AbortError rewrite 643–645 |

The git rev-parse HEAD result in each worktree exactly matched the pinned SHA. The source checkout reported dirty before worktree creation; both isolated worktrees were opened with the requested baseRef and their returned baseSha matched exactly. No production source was edited. Candidate-only endpoint validation requires HTTPS except loopback; the stub-only test endpoint was set to http://127.0.0.1/v1. The injected fetchImpl prevented any network request.

## Test execution

**Node:** v26.13.1

The one owned test file lives in the baseline worktree and resolves web/analysis.mjs from the current working directory. Consequently, the identical harness exercised the baseline module in the baseline worktree and the candidate module in the separate candidate worktree.

Baseline command (working directory: baseline worktree):

    node --test --test-reporter=spec tests/07-equal-abort-fetch-followup.mjs

**Baseline exit:** 0 — 4 tests passed, 0 failed.

Candidate command (working directory: candidate worktree):

    node --test --test-reporter=spec /home/user/.ws-bridge/worktrees/dialectic-grid-4c18d92e/tests/07-equal-abort-fetch-followup.mjs

**Candidate exit:** 0 — 4 tests passed, 0 failed.

Test file SHA-256: c82d0e3b0214ba41db636a6d148e9420b470ea15b9f9140160ca55aa0477d7e7.

### Observed tuples

Tuples below record name, message, code, and the signal state captured at the fetch rejection. A code marked absent means the thrown object had no code property/value (undefined); the JSON test trace renders that missing value as null.

| Case | Error observed at fetchImpl rejection | signal.aborted at rejection | Error thrown by provider |
|---|---|---:|---|
| Transport AbortError before deadline | {name: "AbortError", message: "transport-origin cancellation", code: "ETRANSPORT_CANCEL"} | false | {name: "Error", message: "AI endpoint timed out", code: absent} |
| Actual timer-triggered abort | {name: "AbortError", message: "deadline-triggered fetch abort", code: "ETIMEDOUT"} | true | {name: "Error", message: "AI endpoint timed out", code: absent} |
| Non-AbortError transport rejection | {name: "TypeError", message: "underlying socket reset", code: "ECONNRESET"} | false | {name: "TypeError", message: "underlying socket reset", code: "ECONNRESET"} |
| Negative: transport abort does not fire timeout later | {name: "AbortError", message: "cancelled by transport", code: "ECANCELLED"} | false | {name: "Error", message: "AI endpoint timed out", code: absent} |

The fourth case waited 45 ms after an immediate transport AbortError with a 20 ms deadline. The provider's finally cleanup had cleared the timer; the same signal remained aborted === false after the wait.

**Parity:** All four observed tuples and signal states were identical on baseline and candidate. Baseline and candidate each passed 4/4.

### Harness correction

An initial candidate-only run used a non-loopback HTTP test URL and failed before reaching fetchImpl with Error: AI endpoint requires HTTPS except for loopback (exit 1). That was a harness setup error, not fetch-stage evidence. The endpoint was corrected to the accepted loopback URL and the final baseline and candidate runs above both exited 0. No network was contacted.

## Source-level finding

The baseline catch at web/analysis.mjs:629–631 and candidate catch at web/analysis.mjs:643–645 both perform the equivalent of:

    if (error?.name === "AbortError") throw new Error("AI endpoint timed out");

The check does not consult the local controller or timer. The fetch rejection signal state proves that the two injected events have different provenance, but the catch branch erases the distinction.

## Smallest defensible follow-up contract

Represent this invocation's deadline as its own one-shot timeout outcome, not as an AbortError inferred from name:

1. Start one deadline timer for this invocation.
2. When that timer wins, abort this invocation's controller and reject/settle a distinct timeout sentinel.
3. Order fetch settlement against that timeout outcome (for example, race the fetch promise and the deadline promise); whichever settles first determines the outcome.
4. Translate only the deadline sentinel into the public timeout error. Re-throw a fetch-origin AbortError unchanged, preserving its name, message, and code.
5. Clear the timer in finally.

A check of signal.aborted is a useful provenance guard but, by itself, should not be treated as a complete ordering contract at the exact deadline boundary. The follow-up should retain explicit deadline ownership and first-settlement ordering.

## Uncovered edges

- A fetch transport that throws synchronously rather than returning a rejected Promise.
- Environments where AbortController is unavailable; the current implementation creates no timer in that case but still rewrites an AbortError.
- Rejection at the exact deadline boundary / ordering between transport settlement and the timer callback.
- Validation semantics for timeoutMs at and outside the candidate's 1–120000 ms range.
- Abort after successful fetch fulfillment, including response-body consumption; that lane was intentionally not tested here.
- Custom or cross-realm AbortError-like objects and transport-specific cancellation codes.

Three separate prompt files for the first, second and fourth follow-up edges are staged outside this repository under:

    /home/user/code/chatgpt-tooling/dispatch-staging/dialectic-grid/2026-11-21/

They are not catalog entries or OCP tasks, and have not been dispatched.

## OCP delegation status

The mandatory three follow-up prompts were prepared with distinct ownership and unique task/prompt identifiers:

| Narrow follow-up | Staged file |
|---|---|
| Synchronous fetchImpl throw vs Promise rejection | dispatch-staging/dialectic-grid/2026-11-21/dg07-equal-abort-sync-throw-20261121-b.md |
| AbortController unavailable | dispatch-staging/dialectic-grid/2026-11-21/dg07-equal-abort-no-controller-20261121-c.md |
| Timeout configuration boundaries | dispatch-staging/dialectic-grid/2026-11-21/dg07-equal-abort-timeout-config-20261121-d.md |

**Exact dispatch blocker:** the current projmgrauth tool inventory exposes neither an ocp_task_dispatch action nor an OCP catalog-publish/create action. ocp_prompt_catalog is read-only; ocp_prompt_compose is for composition/operation application, not catalog registration. The required fleet conductor playbook explicitly says to use dedicated OCP MCP tools for task operations and not to use run_workspace_command for dispatch/status/fleet commands. I therefore did not bypass that contract with a shell invocation, create unregistered OCP tasks, or claim delivery. The canonical project ledger already has separate fetch/body/classifier work running and a substantial queued backlog, so I did not create duplicate or blind queued work. The three files are preserved for canonical publication/dispatch once the required typed actions are available.

No browser, network, device, CI, deploy, commit, push, tag, or legacy next.md was used.
