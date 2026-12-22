# DG07 timer deadline race — deterministic falsification

- Canonical OCP: `DIALECTIC-GRID-07-TIMER-DEADLINE-RACE-20261120-9CEFF2`
- Parent: `DIALECTIC-GRID-DG07-ABORT-FU-TIMER-LIFECYCLE-20261120-C-20261120-45BD83`
- Baseline `25b4265`; candidate `7f07e44` (`7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`).
- Parent report read from its checkpoint artifact `/home/user/code/dialectic-grid-timer-45bd83/docs/release-review/07-abort-fu-timer-lifecycle.md` because it was absent from this detached candidate worktree.
- Host-only, offline, synthetic transport; source code unchanged.

## Reproduction

`node docs/release-review/07-timer-fu-deadline-race.proof.mjs`

```text
PASS before-deadline-resolve: resolved; clear=1; abort=0; pending=0
PASS before-deadline-reject: upstream; clear=1; abort=0; pending=0
PASS at-deadline-resolve-first-same-task: resolved; clear=1; abort=1; pending=0
PASS at-deadline-reject-first-same-task: upstream; clear=1; abort=1; pending=0
PASS at-deadline-timer-first-cooperative: AI endpoint timed out; clear=1; abort=1; pending=0
PASS at-deadline-timer-first-ignored: resolved; clear=1; abort=1; pending=0
PASS after-deadline-ignored-abort: resolved; clear=1; abort=1; pending=0
PASS 7/7 deterministic scenarios
```

The virtual scheduler stores the timer callback without sleeping. Test code manually chooses whether it runs before or after Promise resolution/rejection, then drains native microtasks. In the *same-task* cases, the fetch Promise is settled and the timer callback invoked synchronously before native Promise reactions run. Thus even a fetch resolved/rejected first can have its signal aborted before `await fetchImpl(...)` resumes; settlement still follows the already-settled Promise. Conversely, when the timer fires first, cooperative transport rejection yields `AI endpoint timed out`, while noncooperative transport resolution still wins.

Every settled path invokes `clearTimeout` once via `finally`; this includes after a timer callback already fired. The counter measures calls, **not** cancellation of an outstanding timer. No synthetic timers remain queued. The abort event count is 1 whenever the timer is manually fired, 0 otherwise.

## Conclusion and boundaries

The candidate's timer is *abort signalling*, not a guaranteed end-to-end deadline. At and after the deadline, noncooperative fetch can still succeed. This falsifies a hard-deadline invariant, while leaving the ordinary promise-settlement and `finally` cleanup behavior intact. Built-in Node fetch behavior, body-stream stalls, external cancellation, listener reclamation, and real-time timer scheduling are outside this harness. No network, browser, device, CI, push, deploy or tag was used.

## Independent seams worth further review

1. Timer abort versus native fetch/body `AbortError` coercion and providerError classification at the orchestration boundary.
2. Repeated concurrent analyze calls with independent timer IDs and interleaved resolutions.
3. An explicit hard-deadline `Promise.race` design, testing rejection ownership and late transport settlement without unhandled rejections.
