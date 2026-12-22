# DG07 timer follow-up: AbortSignal listener lifetime

- Canonical OCP: `DIALECTIC-GRID-07-TIMER-LISTENER-LIFETIME-20261120-FDC1C0`
- Internal follow-up: `DG07-TIMER-FU-LISTENER-LIFETIME-20261120-B`
- Parent: `DIALECTIC-GRID-DG07-ABORT-FU-TIMER-LIFECYCLE-20261120-C-20261120-45BD83`
- Baseline `25b4265`, candidate `7f07e44`; detached worktree, source files unchanged.
- Parent report read from `/home/user/code/dialectic-grid-timer-45bd83/docs/release-review/07-abort-fu-timer-lifecycle.md`.
- Host-only Node 26.13.1; synthetic endpoint never accessed; no browser, device, CI, network, deployment, tag or push.

## Reproduction

```sh
node docs/release-review/07-timer-fu-listener-lifetime.proof.mjs
```

Exact output:

```text
PASS early-success-transport-listener outcome=resolved add=1 remove=0 active=1 abort=0 transportHeld=false
PASS abort-cooperative-detach outcome=AI endpoint timed out add=1 remove=1 active=0 abort=1 transportHeld=false
PASS abort-ignored-retain-pending outcome=resolved add=1 remove=0 active=1 abort=1 transportHeld=true
PASS abort-detach-but-pending outcome=resolved add=1 remove=1 active=0 abort=1 transportHeld=false
TOTAL 4 passed; zero failed
```

The harness monkeypatches each injected signal's `addEventListener` / `removeEventListener`, tracking listener identities so an unrelated removal does not decrement the count. It inserts one synthetic listener per fetch, controls a deferred fetch promise, and observes the request at least 30 ms after a 12 ms deadline. It tests successful immediate settlement, cooperative abort rejection and detachment, ignored-abort pending retention then late resolution, and detachment without settling the pending promise.

## Findings and ownership

1. Candidate `web/analysis.mjs` creates an `AbortController`, schedules `controller.abort()`, passes its signal to `fetchImpl`, and clears the timeout in `finally` when analysis settles. There is **no provider-level addEventListener call** and no transport-listener removal call. A transport chooses whether to register and remove listeners.
2. A transport's listener may remain attached after successful request completion; the first case deliberately models a poorly cleaned-up transport. This does **not** prove the provider leaked it: the provider has no retained `signal` reference after settlement in this implementation, and a detached signal/listener cycle can be collected. Conversely, a transport that retains the signal or listener can extend lifetime. Registration counters alone do not reveal heap reachability or GC.
3. On deadline, `AbortSignal.aborted` is true and listener receives one event. With cooperative transport the promise rejects and listener is removed; with ignored abort the provider itself remains pending until the injected fetch resolves, even if the transport explicitly removes its listener. Aborting does not forcibly settle arbitrary injected promises.
4. The provider's `finally` timer cleanup occurs only once the awaited transport/body chain settles. The timer has already fired in deadline cases, so `clearTimeout` cannot imply request settlement or transport release.
5. This harness does not instrument Node's built-in fetch internals or prove their listener policy, nor does it run heap snapshots, WeakRef/FinalizationRegistry, forced GC, or production traffic. No claim of actual garbage collection, permanent retention, or user-facing resource growth follows from these counters.

## Release-review disposition

**Advisory cancellation; lifetime is transport-owned.** Provider-owned timeout handle is cleared after settlement, but an ignored signal permits indefinitely pending analysis and a transport can retain its own registered listener. Treat end-to-end timeout enforcement, transport cleanup, and body-stream stalls as distinct issues. No source fix in this review.

## Narrow follow-up seams

- Built-in Node `fetch` vs injected transport: observe real cancellation and resource closure under strictly local loopback with explicit scope approval (current task forbids network).
- Retention provenance: use WeakRef/heap evidence with controlled GC and known external roots; distinguish reachable cycles, pending promises, and eventual collection, never infer GC from add/remove counts.
- Body-stage cancellation: separately instrument `response.text()` never resolving after a resolved fetch to confirm timeout semantics beyond initial transport.

These are separate from the parent's deadline race and body-stall follow-ups; check OCP catalog before any new admission.
