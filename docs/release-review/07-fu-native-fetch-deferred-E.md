# DG07 native Fetch deferred listener oracle E

- OCP: `DIALECTIC-GRID-DG07-NATIVE-FETCH-DEFERRED-LISTENER-E-20261121-20261121-7D5A19`
- Follow-up: `DG07-NATIVE-FETCH-DEFERRED-LISTENER-E-20261121`
- Parent: `DIALECTIC-GRID-20261121-DG07-LISTENER-NATIVE-FETCH-CLEANUP-D-20261121-E2EFB6`
- Pinned baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Node: `v26.13.1`; no production code edits or external HTTP.
- Run: `node --test docs/release-review/07-fu-native-fetch-deferred-E.test.mjs`: **2 pass / 0 fail**.
- Optional: `node --expose-gc --test docs/release-review/07-fu-native-fetch-deferred-E.test.mjs`: **2 pass / 0 fail**.

## Measurements

Counts are `getEventListeners(signal, "abort").length`, independently checked against an instance-method add/remove tracker. Both successful JSON and fully read HTTP 503 diagnostic response gave the same trace in these two runs:

| Observation | Native listener count | Instance adds/removes/active |
| --- | ---: | --- |
| Provider promise settled | 1 | 1 / 0 / 1 |
| One `Promise.resolve()` microtask | 1 | 1 / 0 / 1 |
| `process.nextTick` checkpoint | 1 | 1 / 0 / 1 |
| `setImmediate` checkpoint | 0 | 1 / 1 / 0 |
| Timer 0 ms | 0 | 1 / 1 / 0 |
| Timer +25 ms | 0 | 1 / 1 / 0 |
| Timer +125 ms total | 0 | 1 / 1 / 0 |
| `global.gc()` then immediate, when exposed | 0 | 1 / 1 / 0 |

All observed signals remained `aborted=false`. Node's native Fetch/Undici removes a transport-installed abort listener **asynchronously after body settlement** on this runtime. The measurement brackets removal between the next-tick and immediate checkpoints, not at an exact wall-clock instant. The app installs no explicit listener and clears its own timeout in `finally`.

## Confidence limits

- The wrapper counts only calls to the instrumented signal instance methods; `getEventListeners` offers a second, currently supported view of actually registered listeners. Neither is a complete heap-retention oracle.
- The test intentionally retains a strong reference to the signal through the metrics closure until observations complete. Thus explicit GC cannot establish signal collectability or weak-reference reclamation. Zero listeners does not prove zero Fetch/socket/response retention; nonzero instantaneous listeners do not prove a leak.
- GC is nondeterministic; the optional `--expose-gc` checkpoint records a post-GC state, not a guaranteed collection event.
- Counts and ordering are runtime-specific. Behavioral assertions do not freeze exact Node/Undici listener counts across future versions.
- The loopback HTTP server and all tracked sockets are closed/destroyed in `finally`; no external network traffic, camera, hardware, source change, or deployment.

## Further independent falsification

1. Drop all application strong references and use `WeakRef` plus `FinalizationRegistry` across separate child processes, explicitly reporting nondeterministic GC.
2. Compare abort-before-headers and transport socket teardown timing with listener and `getEventListeners` counts.
3. Vary native Fetch keep-alive/reuse and high-concurrency response body settlement to distinguish transport lifetime from signal listener lifetime.
