# Native fetch pre-header abort and connection teardown — B

- OCP task: `DIALECTIC-GRID-DG07-NATIVE-FETCH-PREHEADER-ABORT-FU-20261121-B-20261121-287FF6`
- Dispatch attempt: `4686dd09d2fa41e1919dc61e7463bb9f`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: only this report and `07-fu-native-fetch-preheaders-B.test.mjs`; no product code changes.
- Runtime: Node v26.13.1.

## Test contract

Run exactly:

```sh
node --test docs/release-review/07-fu-native-fetch-preheaders-B.test.mjs
```

Two real native Node fetch cases use an HTTP server bound to IPv4 loopback and intentionally withhold response headers. The timeout scenario exercises the provider's 100 ms abort; the disconnect scenario destroys the peer socket after 20 ms while the provider timeout is 1500 ms. They remain separate so timeout cancellation is distinguishable from transport rejection.

The test records wrapper-observed abort listener additions/removals and native `getEventListeners(signal, 'abort')` counts at settlement, microtask, nextTick, immediate, and timers 0/25/125 ms. It separately records request-close, response-close and socket-close, asserts bounded settlement and zero unhandled rejections, and closes all remaining sockets in fixture cleanup. A retained strong reference is intentional; listener presence alone is not described as a leak.

## Exact verification evidence

- Run timestamp (UTC): `2026-11-21T19:38:03.196Z`
- Per-case diagnostic timestamps: timeout `2026-11-21T19:38:03.553Z`; disconnect `2026-11-21T19:38:03.710Z`
- Node: `v26.13.1`
- Exact command: `node --test docs/release-review/07-fu-native-fetch-preheaders-B.test.mjs`
- Result: **2 tests; 2 passed; 0 failed; 0 cancelled; 0 skipped; 0 todo** (488.901 ms TAP duration; process exit 0)
- Test SHA-256: `d0357881e2011119660f6e36328fa0c0393b431e61d87cb9c81447c854605da1`
- Pinned HEAD observed: `25b4265de3afcd0847f22a4fe389b73e6662857a`

### Timestamped listener samples

Timeout: settlement occurred after 103 ms. Each sample showed additions/removals `1/1`, wrapper active `0`, native active `0`, aborted `true`.

| Stage | Timestamp UTC | Adds/removes | Wrapper/native active |
|---|---|---:|---:|
| settlement | 2026-11-21T19:38:03.420Z | 1/1 | 0/0 |
| microtask | 2026-11-21T19:38:03.423Z | 1/1 | 0/0 |
| nextTick | 2026-11-21T19:38:03.423Z | 1/1 | 0/0 |
| immediate | 2026-11-21T19:38:03.425Z | 1/1 | 0/0 |
| timer0 | 2026-11-21T19:38:03.426Z | 1/1 | 0/0 |
| timer25 | 2026-11-21T19:38:03.452Z | 1/1 | 0/0 |
| timer125 | 2026-11-21T19:38:03.552Z | 1/1 | 0/0 |

Disconnect: settlement occurred after 28 ms. Each sample showed additions/removals `1/1`, wrapper active `0`, native active `0`, aborted `false`.

| Stage | Timestamp UTC | Adds/removes | Wrapper/native active |
|---|---|---:|---:|
| settlement | 2026-11-21T19:38:03.583Z | 1/1 | 0/0 |
| microtask | 2026-11-21T19:38:03.583Z | 1/1 | 0/0 |
| nextTick | 2026-11-21T19:38:03.583Z | 1/1 | 0/0 |
| immediate | 2026-11-21T19:38:03.583Z | 1/1 | 0/0 |
| timer0 | 2026-11-21T19:38:03.585Z | 1/1 | 0/0 |
| timer25 | 2026-11-21T19:38:03.610Z | 1/1 | 0/0 |
| timer125 | 2026-11-21T19:38:03.710Z | 1/1 | 0/0 |

### Outcomes and cleanup

| Scenario | Provider outcome | Native fetch outcome | Request/socket evidence | Unhandled |
|---|---|---|---|---:|
| Timeout | `AI endpoint timed out` | `AbortError: This operation was aborted` | one request; request-close and socket-close observed; open sockets 0 | 0 |
| Peer disconnect | `fetch failed` | `TypeError: fetch failed` | one request; request-close and socket-close observed; open sockets 0 | 0 |

Both server event traces contained `socket-open`, `request`, `request-close`, `socket-close`, `response-close`. Timeout ended on the abort path (`aborted=true)); disconnect ended on transport failure without marking the signal aborted (`aborted=false)). The test finally destroys any remaining peer sockets and awaits server closure.

This is an observed pass for Node v26.13.1 and this loopback interleaving; it is not a cross-version proof or a universal claim about Undici's internal listener lifetime.

## Campaign follow-ups

The project task inventory was checked to avoid collisions. Existing queued work already covers pre-header timeout/disconnect offsets, listener-GC, request ordering, and Node-version conformance. The three new investigations below target distinct remaining seams: malformed/incomplete header termination, IPv6 loopback parity, and isolation between concurrent sibling requests.

The three prompt payloads are preserved below as individually named, self-contained prompt-file contents. They are not written as extra repository files because this task's exclusive file ownership is limited to this report and its test. They are ready for canonical catalog/task admission when the operator confirms capacity and exposes its dispatch path. No browser clicks, queue files or manual delivery are used.

### Native fetch partial-header termination oracle

- OCP task: `DIALECTIC-GRID-DG07-PREHEADER-PARTIAL-HEADER-TEARDOWN-FU1-20261121`
- Catalog prompt: `dialectic-grid-dg07-preheader-partial-header-teardown-fu1-20261121`
- Preserved prompt payload: `docs/release-review/07-fu-preheader-partial-header-FU1.test.mjs`

```text
@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane execution

- OCP task: DIALECTIC-GRID-DG07-PREHEADER-PARTIAL-HEADER-TEARDOWN-FU1-20261121
- Catalog prompt: dialectic-grid-dg07-preheader-partial-header-teardown-fu1-20261121
- Prompt operation: -
- Scheduling priority: 70

# Native fetch partial-header termination oracle

Parent: DIALECTIC-GRID-DG07-NATIVE-FETCH-PREHEADER-ABORT-FU-20261121-B-20261121-287FF6.
Pinned baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a.
Own only `docs/release-review/07-fu-preheader-partial-header-FU1.test.mjs` and its matching `.md` report. HOST ONLY. Real Node native fetch against loopback; no external HTTP, no product source modifications, no browser/device/network access.

Build a focused test matrix where the loopback server emits an intentionally incomplete HTTP status/header prefix (for example status line only, status plus partial header, and complete headers with body withheld) and then terminates the socket. Contrast orderly end/FIN with abrupt reset only where Node's supported server primitives can produce each distinction. Keep pre-header and post-header cases explicitly separate. Do not duplicate existing timeout-vs-disconnect offset sweeps, generic listener-GC work, or installed-Node version inventory.

Acceptance:
- Exact `node --test docs/release-review/07-fu-preheader-partial-header-FU1.test.mjs` passes 100%.
- Assert bounded settlement, actual fetch/provider error classes and messages, no unhandled rejection, request/response/socket event order, and server/socket cleanup. Do not assume a deterministic error class for deliberately malformed partial responses unless observed and justified.
- Instrument abort listener add/remove and `getEventListeners(signal, 'abort')` at settlement, microtask, nextTick, immediate, timer 0/25/125 ms; report counts and ISO timestamps.
- Include Node version, exact command, pass/fail counts, sha256sum, run timestamp, observations/limitations, and this OCP identity in the report.
- No external traffic, downloads, hardware, or product code changes. Leave concrete follow-up tasks only for reproduced gaps.

MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
/home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
/home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
legacy queue files. When you identify a substantial independent operation field that
cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
child to propagate it unchanged to its children. Retain integration responsibility:
worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
and record durable checkpoints. No child may exceed the hardware safety boundaries
above. Use operator skill yourself even if workers are not needed, for task/checkpoint
evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
```

### IPv6 loopback native fetch pre-header conformance

- OCP task: `DIALECTIC-GRID-DG07-PREHEADER-IPV6-LOOPBACK-CONFORMANCE-FU2-20261121`
- Catalog prompt: `dialectic-grid-dg07-preheader-ipv6-loopback-conformance-fu2-20261121`
- Preserved prompt payload: `docs/release-review/07-fu-preheader-ipv6-FU2.test.mjs`

```text
@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane execution

- OCP task: DIALECTIC-GRID-DG07-PREHEADER-IPV6-LOOPBACK-CONFORMANCE-FU2-20261121
- Catalog prompt: dialectic-grid-dg07-preheader-ipv6-loopback-conformance-fu2-20261121
- Prompt operation: -
- Scheduling priority: 70

# IPv6 loopback native fetch pre-header conformance

Parent: DIALECTIC-GRID-DG07-NATIVE-FETCH-PREHEADER-ABORT-FU-20261121-B-20261121-287FF6.
Pinned baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a.
Own only `docs/release-review/07-fu-preheader-ipv6-FU2.test.mjs` and its matching `.md` report. HOST ONLY. Use real Node native fetch and loopback only. No external HTTP, no product source modifications, no downloads, no device/browser activity.

Investigate whether equivalent pre-header timeout and server-disconnect behavior holds on IPv6 loopback (`::1`) compared with the existing IPv4 (`127.0.0.1`) fixture. Probe local IPv6 availability without external access; classify unavailable/bind-denied IPv6 as an explicit capability skip rather than silently falling back to IPv4. Do not become a generic Node version matrix or repeat the existing disconnect-offset race work.

Acceptance:
- Exact `node --test docs/release-review/07-fu-preheader-ipv6-FU2.test.mjs` passes 100%, with an explicit supported/unsupported IPv6 outcome.
- For each supported family, distinguish provider timeout/AbortError from transport TypeError; assert bounded settlement, no unhandled rejection, one request, eventual server/socket cleanup and zero live sockets.
- Instrument AbortSignal listener add/remove and `getEventListeners(signal, 'abort')` at settlement, microtask, nextTick, immediate, timer 0/25/125 ms; preserve timestamped per-stage counts.
- Record exact Node version, address family, bind result, exact test command and counts, sha256sum, ISO run timestamps, limitations and this OCP identity in the report.
- Loopback only; no product source or external network changes. Create follow-ups only for reproducible family-specific differences.

MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
/home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
/home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
legacy queue files. When you identify a substantial independent operation field that
cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
child to propagate it unchanged to its children. Retain integration responsibility:
worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
and record durable checkpoints. No child may exceed the hardware safety boundaries
above. Use operator skill yourself even if workers are not needed, for task/checkpoint
evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
```

### Concurrent pre-header fetch cancellation isolation

- OCP task: `DIALECTIC-GRID-DG07-PREHEADER-CONCURRENT-SIBLING-ISOLATION-FU3-20261121`
- Catalog prompt: `dialectic-grid-dg07-preheader-concurrent-sibling-isolation-fu3-20261121`
- Preserved prompt payload: `docs/release-review/07-fu-preheader-sibling-isolation-FU3.test.mjs`

```text
@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane execution

- OCP task: DIALECTIC-GRID-DG07-PREHEADER-CONCURRENT-SIBLING-ISOLATION-FU3-20261121
- Catalog prompt: dialectic-grid-dg07-preheader-concurrent-sibling-isolation-fu3-20261121
- Prompt operation: -
- Scheduling priority: 70

# Concurrent pre-header fetch cancellation isolation

Parent: DIALECTIC-GRID-DG07-NATIVE-FETCH-PREHEADER-ABORT-FU-20261121-B-20261121-287FF6.
Pinned baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a.
Own only `docs/release-review/07-fu-preheader-sibling-isolation-FU3.test.mjs` and its matching `.md` report. HOST ONLY. Real Node native fetch to a loopback server only; no external HTTP or product source changes.

Probe two independent concurrent provider/native-fetch operations with separate AbortSignals and separate loopback sockets: abort or disconnect one request before headers while the sibling remains pending, then settle the sibling independently (one success after headers/body or a second bounded timeout). Verify cancellation and transport failure remain per-request and do not cross-abort or strand the sibling. Keep the matrix small and deterministic; do not duplicate single-request timeout-vs-disconnect timing sweeps, listener-GC studies or Node version inventory.

Acceptance:
- Exact `node --test docs/release-review/07-fu-preheader-sibling-isolation-FU3.test.mjs` passes 100%.
- Assert both request identities, independent signal state and listener counts, bounded settlement, correct per-operation error/fulfilment classification, no unhandled rejection, and eventual closure of all server sockets.
- Capture AbortSignal add/remove plus `getEventListeners(signal, 'abort')` at settlement, microtask, nextTick, immediate, timer 0/25/125 ms for each operation with ISO timestamps.
- Include Node version, exact test command, pass/fail counts, sha256sum, timestamped event trace, OCP identity, and limitations in the report.
- Loopback only, no product source edits or external traffic. Follow-ups only for a reproducible isolation/cleanup defect.

MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
/home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
/home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
legacy queue files. When you identify a substantial independent operation field that
cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
child to propagate it unchanged to its children. Retain integration responsibility:
worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
and record durable checkpoints. No child may exceed the hardware safety boundaries
above. Use operator skill yourself even if workers are not needed, for task/checkpoint
evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
```


## Dispatch evidence / blocker

No follow-up OCP task was created or dispatched in this worker run. The currently available authenticated projmgrauth tool surface exposes OCP task inspection and task creation, but no dedicated `ocp_task_dispatch` action. The ChatGPT Fleet skill explicitly reserves dispatch to its dedicated OCP dispatch action and disallows using workspace shell commands for dispatch/status/fleet commands. Therefore I did not substitute a shell CLI or manual browser send, and I did not claim these prompts were delivered.

Previous lifecycle evidence for this same task records a prior fail-closed attempt with operator admission blocked by `generation target reached` and `concurrent_window_cap=0`; that is historical evidence, not a fresh capacity observation for this attempt. Current blocker for this turn is the unavailable canonical dispatch action through the authenticated tool set. The three unique, executable prompt payloads above are preserved for a later operator admission window. Before dispatch, recheck current fleet capacity and deduplicate against current OCP inventory.

## Reproducibility

The test is intentionally static and local. No external HTTP, web sources, devices, repository product source, commit, push, tag, CI, or deployment was used.
