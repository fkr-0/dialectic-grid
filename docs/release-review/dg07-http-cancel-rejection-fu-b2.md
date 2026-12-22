# DG07 HTTP cancellation rejection oracle — FU-B2 (2026-11-21)

- Durable OCP: `DIALECTIC-GRID-DG07-FU-B-CANCEL-REJECTION-UNHANDLED-20261121-20261121-D0379F`
- Parent: `DIALECTIC-GRID-20261121-DG07-HTTP-ABORT-LISTENER-CANCEL-FU-C-20261121-65BBA7`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: test-only; no application changes, commit, deployment or live network.

## Findings

The candidate reference model, **not the current provider**, catches synchronous cancel throws and handles cancellation thenable assimilation rejection. An accessor throwing from the returned thenable is transformed by `Promise.resolve` into a rejected promise, which the attached `.catch` consumes; it does not enter the synchronous catch. Promise rejection, reentrant abort, repeated abort and never-settling cancel cannot replace the first abort outcome or block settlement. Listener add/remove, reader read/release and exactly-once cancellation counts are checked per case.

Process-level `unhandledRejection` is observed in a separate Node subprocess for each of eight cases; `--unhandled-rejections=warn` plus empty stderr assertions guards missed process events. Each child is killed by a 1200 ms watchdog; the reference race has a 70 ms local watchdog. No child leaks an active request to subsequent cases.

The pinned `web/analysis.mjs` provider still awaits a fulfilled HTTP 503 `response.text()` directly. A fake response whose `text()` never settles remains pending 35 ms after its 5 ms controller deadline, although the signal is aborted. This is a deliberately documented **current-app gap**, not a failing reference test.

## Verbatim verification

```text
$ node --test docs/release-review/dg07-http-cancel-rejection-fu-b2.test.mjs
✔ isolated reference cancellation: then-get-throw (107.332387ms)
✔ isolated reference cancellation: then-get-reject (104.670118ms)
✔ isolated reference cancellation: sync-throw (100.547859ms)
✔ isolated reference cancellation: promise-reject (106.003323ms)
✔ isolated reference cancellation: abort-reentrant (106.722617ms)
✔ isolated reference cancellation: never-settle (97.57014ms)
✔ isolated reference cancellation: normal (106.788391ms)
✔ isolated reference cancellation: pre-abort (106.781ms)
✔ pinned provider: fulfilled 503 body ignores deadline, unlike reference (36.812925ms)
ℹ tests 9
ℹ suites 0
ℹ pass 9
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 939.137989
```

## Follow-up dispatch attempts (fail-closed)

Three distinct canonical prompt files were authored with the recursive delegation contract and submitted together using `chatgpt-ops run ... --project dialectic-grid --priority 75`:

| Scope | Native OCP task ID | Result |
|---|---|---|
| Hostile cancel getter / proxy | `DIALECTIC-GRID-20261121-DG07-CANCEL-REJECTION-B2-GETTER-20261121-14F9CB` | delivery rejected |
| Late rejection ordering | `DIALECTIC-GRID-20261121-DG07-CANCEL-REJECTION-B2-LATE-20261121-A82E17` | delivery rejected |
| Native stream parity | `DIALECTIC-GRID-20261121-DG07-CANCEL-REJECTION-B2-NATIVE-20261121-2C3248` | delivery rejected |

Exact common refusal: `ABC RPC remote error: fleet chatgpt/0 requires 1 safe target removals to heal window 774437957 but only 0 non-active targets are proven recyclable; refusing destructive mutation`. No manual browser intervention, retries or service restart were attempted. The three prompts remain executable for an operator-controlled later dispatch after verified safe capacity recovery; this is **not** successful delivery.

## Limitations / follow-up seams

- This reference does not exercise cancellation accessors on a *native* ReadableStream reader; native streams generally expose method-based cancellation, while custom readers can be hostile proxies.
- The reference cancellation contract is an oracle, **not a production patch**; integration and timeout/error precedence must be verified independently.
- Child process output is intentionally compact: each scenario asserts exact counters but does not retain individual JSON records. Re-running the fixture rechecks them.
- Cross-runtime parity and native fetch connection lifecycle are not established here.
