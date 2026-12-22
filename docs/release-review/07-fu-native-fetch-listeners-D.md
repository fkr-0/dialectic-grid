# DG07 native Node fetch AbortSignal listener oracle D

- OCP: `DIALECTIC-GRID-20261121-DG07-LISTENER-NATIVE-FETCH-CLEANUP-D-20261121-E2EFB6`
- Follow-up identity: `DG07-LISTENER-BALANCE-NATIVE-D-20261121`
- Parent: `DIALECTIC-GRID-DG07-CANCEL-LIFECYCLE-FU-C-LISTENER-BALANCE-20261121-DB6132`
- Pinned baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Product source: unchanged. Native `globalThis.fetch` uses a loopback `127.0.0.1` HTTP server; no external provider requests.
- Command: `node --test docs/release-review/07-fu-native-fetch-listeners-D.test.mjs`
- Result: **4 tests, 4 pass, 0 fail, 0 skipped**, Node built-in test runner.

## Observed signal instrumentation

The provider passes a fresh controller signal into `fetchImpl`. The injected wrapper instruments only that signal's own `addEventListener` and `removeEventListener` methods, then calls **real native Node fetch**. This does not replace the HTTP implementation. Recorded handlers are identified by object identity; stack samples are captured at calls. The provider itself calls neither method. These additions are attributable to native fetch/undici transport, not `web/analysis.mjs`.

| Scenario | Observed at assertion | Outcome |
| --- | --- | --- |
| Successful JSON response | 1 add, 0 removes, 1 active | fulfilled and parsed |
| HTTP 503 with body read | 1 listener event, 1 active | rejected HTTP 503 |
| Slow HTTP 200 response body, 75 ms abort | 2 listener events, 0 active | rejected timeout |
| Three parallel success/503/abort | 0 active across all three signals at assertion | fulfilled/rejected/rejected |

**Interpretation:** The successful and HTTP-error single-case observations demonstrate that `fetch` does not necessarily synchronously call `removeEventListener` by the time its response body settles. The parallel observation (all zero active) shows that later event-loop activity can alter bookkeeping. A zero or nonzero instantaneous wrapper count is not proof of actual leaked resources. Native fetch may retain handlers with internal once/weak lifecycle, and GC, response, and socket lifetimes are separate.

## Limitations and falsification surface

- Observations are specific to the installed Node/undici runtime and callback timing; tests assert behavioral outcomes, controller isolation, and limited structural bookkeeping invariants, **not** an exact cross-version count.
- Only overrides of signal instance methods are visible. An internal call using `EventTarget.prototype`, native fast path, weak listeners, or listener options not represented by object identity may be missed. The active set reflects wrapper observations, not authoritative EventTarget registrations.
- The server closes all connections and destroys tracked sockets in `finally`; tests do not rely on global Internet or live providers.
- Application-owned listeners: **zero**; any transport listener visible through wrapper instrumentation is not the app's cleanup obligation. Source currently clears its abort timer in `finally` but cannot force arbitrary injected transports to settle.
- Follow-up: measure delayed removal/GC behavior and introspection independent of instance overrides; instrument abort-before-headers and server disconnection separately; investigate native fetch keep-alive/socket reuse without conflating sockets with listeners.

## Reproduction

Run `node --version` and then:

    node --test docs/release-review/07-fu-native-fetch-listeners-D.test.mjs

The test output includes scenario diagnostics. No production source, sibling artifacts, credentials, or hardware were touched.
