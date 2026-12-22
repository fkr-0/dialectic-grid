# DG07 native fetch WeakRef / FinalizationRegistry GC probe — A

- OCP: `DIALECTIC-GRID-DG07-NATIVE-FETCH-WEAKREF-GC-FU-20261121-A-20261121-8EC130`
- Parent: `DIALECTIC-GRID-DG07-NATIVE-FETCH-DEFERRED-LISTENER-E-20261121-20261121-7D5A19`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: local native Node `fetch` only, IPv4 loopback server, no external request and no production source edit.

## Reproduction

    node --expose-gc --test docs/release-review/07-fu-native-fetch-weakref-gc-A.test.mjs

Each test starts a separate Node process with `--expose-gc`, opens a disposable 127.0.0.1 server returning 200 or 503, reads the body, closes the server and all tracked sockets, drops scoped controller/signal/response and promise references, then retries GC at most 24 times with 20 ms task boundaries. A 12 s watchdog bounds each child and is cleared after normal exit.

## Observations (Node v26.13.1)

| HTTP scenario | GC rounds | Controller weak unreachable | Response weak unreachable | Signal weak unreachable | FinalizationRegistry |
|---|---:|---|---|---|---|
| 200 | 24 | yes (first observation) | yes (first observation) | **no** | controller, response |
| 503 | 24 | yes (first observation) | yes (first observation) | **no** | controller, response |

Both scenarios classify **inconclusive-at-bound** for complete collection; signal retained through the bounded observation period. The test records this evidence in Node test diagnostics rather than asserting collection is deterministic. A later runtime or timing may change observations without failing the fixture.

## Interpretation / limitations

- WeakRef reachability is an observation, not proof of the retaining path. Signal retention does **not** establish that the abort listener is still registered. Listener removal is a separate property requiring `getEventListeners` or insertion/removal instrumentation while a strong reference is held; this probe explicitly records `listenerRemovalProven: false`.
- Finalization callbacks are asynchronous and not guaranteed to occur within any deadline; absence is not evidence of permanent retention. WeakRef dereferencing keeps the object alive until the end of the current JS job, so each check follows an awaited timer/task boundary.
- The response is consumed completely and the HTTP connection is explicitly closed. The observed signal retention could be associated with Node/Undici internals, connection state, pending implementation cleanup or other references; no causal mechanism is established here.
- Process isolation prevents persistent caches, weak references, registries and HTTP connections from one scenario contaminating the next. This does not imply hermetic OS memory measurements.
- No inference about a provider-level leak can be drawn from native fetch alone. Cross-check with the parent provider-focused deferred-listener experiment.

## Independent follow-ups

1. Compare post-settlement signal retention with and without an explicit `abort()` after response body consumption, separate process per variant, without inferring listener removal.
2. Compare native fetch body consumption versus `response.body.cancel()` for 200/503, measuring WeakRef signal retention under fixed bounded GC rounds.
3. Repeat on a second installed Node LTS/runtime with a version-pinned matrix and non-deterministic outcome classification; require local-only HTTP and no network dependency.
