# DG07 native fetch keep-alive reuse / listener attribution oracle G

- OCP: `DIALECTIC-GRID-DG07-NATIVE-FETCH-KEEPALIVE-G-20261121-20261121-437AF0`
- Follow-up: `DG07-NATIVE-FETCH-KEEPALIVE-G-20261121`
- Parent: `DIALECTIC-GRID-20261121-DG07-LISTENER-NATIVE-FETCH-CLEANUP-D-20261121-E2EFB6`
- Baseline SHA: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Product source unchanged; test owns only loopback HTTP. Node.js `v26.13.1`.
- Reproduction: `node --test docs/release-review/07-fu-native-fetch-keepalive-G.test.mjs`
- Result: **3 tests / 3 pass / 0 fail** on first corrected instrumentation run. An initial run failed because full stack ancestry was misattributed to application code; immediate registration frames are now used instead.

## Per-signal / per-socket observations

All numbers below are measurements from one observed run, not version-independent invariants. `active` is the count derived from instrumented instance-method add/remove events; it is not an authoritative inventory of Node/Undici listeners.

| Phase | Signal tag | Aborted | add/remove/active immediate | add/remove/active after 30 ms | Server socket |
| --- | --- | --- | --- | --- | --- |
| sequential | ok1 | no | 1/1/0 | 1/1/0 | #1 |
| sequential | ok2 | no | 1/1/0 | 1/1/0 | #2 |
| sequential | fail3 | no | 1/1/0 | 1/1/0 | #1 |
| sequential | ok4 | no | 1/1/0 | 1/1/0 | #2 |
| sequential | fail5 | no | 1/0/1 | 1/1/0 | #1 |
| parallel | okA | no | 1/1/0 | 1/1/0 | #1 |
| parallel | failB | no | 1/1/0 | 1/1/0 | #2 |
| parallel | slowC | yes | 1/1/0 | 1/1/0 | #3, closed |
| parallel | okD | no | 1/1/0 | 1/1/0 | #4 |
| parallel | failE | no | 1/1/0 | 1/1/0 | #5 |
| after abort | slowFirst | yes | 1/1/0 | 1/1/0 | #1, closed |
| after abort | okAfter | no | 1/0/1 | 1/1/0 | #2, open |

Sequential socket #1 served ok1 → fail3 → fail5, socket #2 served ok2 → ok4; both were open during the delayed signal check. Thus **socket retention and a visible abort-listener registration do not have equivalent lifetime**. Successful sequential and HTTP-503 request bodies did not force socket closure; aborted body reads did in these runs. Parallel requests used separate sockets during concurrency.

## Attribution and limitations

- A fresh AbortController is created per invocation by the product. The wrapper instruments only each signal passed into native fetch; the immediate add/remove stack frame is transport-side, not application-side.
- Ancestor stack frames include `web/analysis.mjs` because the application invokes the wrapper. Searching the entire stack for this filename falsely attributes native listener calls to the application.
- Native undici can bypass instance method overrides; weak listeners and GC are unmeasured. `active = 0` is not proof of zero actual native registrations, and `active = 1` is not proof of a leak.
- A retained keep-alive socket is a transport resource, independent of controller signal lifespan. No socket-count assertion is made across Node versions. The test asserts request outcomes, signal distinctness, server attribution, and cleanup.
- Every test uses `server.closeAllConnections()`, tracked socket destruction, and awaits `server.close()` in `finally`; no external provider contact.
- Follow-ups needed: attribution through non-instance instrumentation, abort/preheader race and pooling, and cross-runtime timing stability. Three corresponding canonical prompt drafts are stored as task-specific agent prompts, pending capacity.

## Fleet dispatch status

Read-only `chatgpt-ops status` on 2026-11-21 showed five live windows, each at 16/16 tabs (80/80); two slots leased, 40 OCP tasks running. Dispatch is not claimed. Preserve existing live targets; submit these prompts through the canonical operator only once capacity is safely available, after checking exact prompt/task identity for duplicates.
