# DG07 Abort follow-up: timer lifecycle

- OCP: `DIALECTIC-GRID-DG07-ABORT-FU-TIMER-LIFECYCLE-20261120-C-20261120-45BD83`
- Parent: `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-TIMEOUT-CANCEL-20261120-8C80EE`
- Baseline: `25b4265`; candidate: `7f07e44`.
- Host-only, offline, source unchanged; independent detached worktree.
- Parent evidence `docs/release-review/07-fu-wire-http-error-abort.md` was absent in original working tree at inspection time.

## Executable evidence

Run `node docs/release-review/07-abort-fu-timer-lifecycle.proof.mjs` using Node 26.13.1. The harness imports candidate `web/analysis.mjs`, provides synthetic grid/local analysis, injects a fake `fetchImpl`, overrides and restores global timers, and never contacts the endpoint.

| Scenario | Result | clearTimeout calls | abort notifications |
|---|---|---:|---:|
| fast-success | resolved | 1 | 0 |
| fast-error | rejected original `upstream` | 1 | 0 |
| deadline-cooperative | rejected `AI endpoint timed out` | 0 (timer fired) | 1 |
| deadline-ignored | **resolved after expiry** | 0 (timer fired) | 1 |
| duplicate-abort-event | rejected `AI endpoint timed out` | 0 (timer fired) | 2 |

All assertions pass. No fake timers remain queued on settlement.

## Mechanism and scope

In `createOpenAICompatibleProvider` (candidate `web/analysis.mjs` lines 607–649), `setTimeout(() => controller.abort(), timeoutMs)` signals cancellation, but the outcome still awaits `fetchImpl` and subsequently `response.text()`. The signal is advisory to injected transports. A fetch that ignores abort remains pending forever or settles successfully after the deadline. This is a deterministic counterexample to enforcing an end-to-end timeout, **not** a claim that built-in Node fetch ignores AbortSignal.

`finally` clears an outstanding timer on any settled path. The code does not explicitly remove abort listeners held by an injected transport; the harness observes the signal but does **not** prove listener reclamation/GC. A duplicate synthetic abort event causes two notifications, yet only one rejection.

## Gaps for independent follow-ups

1. Promise settlement at exactly the timer deadline and microtask ordering under a deterministic virtual clock; verify both resolve and reject paths.
2. Retained signal listeners, transport cleanup, and pending forever requests; check whether cancellation can be guaranteed without relying on transport cooperation.
3. Timeout while awaiting response body or HTTP error-body text, including late reject and immediate response followed by stalled text.

No source fix, Git commit, network request, browser, CI, deployment, or tag was performed.
