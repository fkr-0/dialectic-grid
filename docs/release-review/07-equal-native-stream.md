# DG07 — Native HTTP stream cancellation parity

## Identity and boundary

- OCP task: DIALECTIC-GRID-NATIVE-STREAM-20261120-A58BBE
- Catalog prompt: dialectic-grid-native-stream-20261120-a58bbe
- Parent: DIALECTIC-GRID-07-TIMEOUT-EQUAL-ORDER-20261120-C0B555
- Baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a
- Candidate: 7f07e440acdb1cd5dc9b975ec1f69b23424e27e
- Runtime: Node.js v26.13.1
- Dedicated test: node --test tests/web_native_stream_parity.mjs
- Full Web suite: node --test tests/web_*.mjs
- Scope: test-only plus this report and isolated follow-up prompt artifacts. No production source changed.
- Network boundary: only an ephemeral 127.0.0.1 HTTP server; no external network, provider, browser, device, CI, deployment, or Git mutation.

The requested parent report docs/release-review/07-timeout-equal-order.md was not present in the candidate worktree. The related docs/release-review/07-followup-stream-budget.md and docs/release-review/07-web-analysis.md were reviewed. Existing catalog tasks were checked to avoid re-issuing the already queued native WHATWG cancellation, Unicode cancellation, and adapter-integration scopes.

## Test design

tests/web_native_stream_parity.mjs owns one bounded HTTP fixture and observes request/response lifecycle timestamps. It drives the production provider wrapper without changing it:

1. **Fetch timeout before headers:** the fixture accepts a request but withholds response headers. Native fetch is aborted at the provider deadline and the server sees an incomplete response close.
2. **Body timeout after headers:** the fixture flushes headers and one incomplete JSON chunk, then stalls. Fetch resolves at headers; the later response.text read is interrupted by the same deadline. The server sees a close with writableEnded=false and no finish.
3. **Injected transport honors abort:** a deterministic injected fetchImpl listens to the passed signal and rejects its body read with AbortError. Its ordering matches the provider timeout path.
4. **Injected transport ignores abort:** its body promise does not observe the signal. The signal becomes aborted at the deadline, but analyze() remains pending until the fixture explicitly resolves the body promise.
5. **No-body settlement:** native HTTP 204 completes normally. Parsing empty text rejects with SyntaxError, but the response has already emitted finish and closes with writableEnded=true. The injected no-body case likewise settles before deadline and retains signal.aborted=false even after the deadline would have elapsed.
6. **Shutdown:** the fixture destroys any remaining keep-alive sockets, waits for socket close events, and asserts zero open sockets.

No-body settlement is deliberately not counted as cancellation: a normal empty response finishes successfully at the HTTP layer, even though JSON parsing of its empty body fails.

## Results

### Dedicated test

node --test tests/web_native_stream_parity.mjs: **6/6 passed**, exit 0, about 1.17 s.

Observed event timing from the passing full-suite run (milliseconds relative to fixture module start):

| Scenario | Evidence | Timing |
|---|---|---:|
| Native fetch stalls before headers | request observed → response close, writableEnded=false | request 38.36; close 139.44; provider elapsed 125.49 |
| Native body stalls after headers | request → headers → first chunk → response close, writableEnded=false | 145.05 → 145.96 → 146.16 → 264.76; provider elapsed 121.06 |
| Injected transport honors abort | fetch return → body read start → transport abort listener | provider elapsed 120.86 |
| Injected transport ignores abort | signal aborted; body promise still pending after an additional 180 ms; resolves only when test releases it | test elapsed 185.88 |
| Native 204 empty body | response finish, then normal close with writableEnded=true | 582.16 → 582.22 |
| Injected no-body settlement | signal remains un-aborted after waiting beyond the 500 ms deadline | checked at 1103.01 |
| Fixture shutdown | socket tracker reports no remaining sockets | 1109.83; open sockets 0 |

### Existing Web regression suite

node --test tests/web_*.mjs: **35/35 passed**, exit 0, about 1.19 s. This includes the existing provider, analysis, grid-core and collaboration tests plus the six new scenarios.

## Baseline/candidate source comparison

The baseline provider consumed successful responses with await response.json(). Candidate 7f07e44 prefers response.text(), bounds the resulting string, parses JSON, and falls back to JSON-only injected fixtures. Both versions pass the controller signal to fetchImpl, keep the timer active through response-body consumption, convert a native AbortError to the generic timeout error, and clear the timer in finally.

The candidate text() path is therefore not a native-fetch cancellation regression in these probes. On Node native fetch, aborting after headers interrupts the in-progress body read and tears down the incomplete HTTP response. The existing timeout wrapper also avoids treating a normally settled empty body as an abort.

Source anchors: candidate web/analysis.mjs:607-615 creates the controller, deadline and signal; 638-642 selects/reads/parses the body; 643-648 maps AbortError and clears the timer. The baseline web/analysis.mjs:596-605 has the same timer/signal arrangement, while 627-634 consumes response.json() and clears the timer. Candidate-only changes include timeout validation at line 600 and the text()/JSON-only compatibility path at lines 638-641.

## Finding: injected transport must honor the signal through body consumption

The injected interface is deadline-equivalent only when its returned body reader cooperates with the passed AbortSignal. A stub whose fetchImpl returns headers promptly but whose response.text() promise ignores the signal remains pending after the controller aborts. The provider awaits that promise and does not independently race it against the deadline. This is an adapter-contract limitation, not an observed failure of Node's built-in fetch.

**Recommendation (not implemented):** explicitly document that injected fetchImpl implementations must propagate options.signal through response-body reads, and add a contract test for a compliant transport. Consider an outer deadline race only if its semantics also cancel/release the underlying body reader; racing alone would settle the caller while leaving transport work live.

## Limits and follow-up

- The test covers Node v26.13.1 and a local HTTP/1.x server; it does not claim equivalent behavior for other Node versions, browsers, or third-party fetch implementations.
- The injected non-cooperation case is intentionally synthetic: the transport violates AbortSignal cooperation to demonstrate the caller-visible consequence.
- Timer/abort simultaneous-tick precedence is not measured here; it belongs to the equal-order lane.
- The existing queued native WHATWG body cancellation follow-up is distinct from the narrower HTTP request-before-headers, peer-EOF/content-length, and fixture teardown follow-ups preserved beside this report.
- No source patch is proposed. The native path passes; the injected behavior is surfaced as a contract risk for later decision.

## Recursive campaign follow-ups and dispatch status

Three distinct follow-up prompts were preserved as complete, uniquely identified files:

- agent-prompts/DG07-NATIVE-FETCH-PREHEADERS-FU-20261121-A.md — request/socket abort before response headers.
- agent-prompts/DG07-NATIVE-HTTP-PEER-EOF-FU-20261121-B.md — peer-originated Content-Length underflow and premature EOF versus client abort.
- agent-prompts/DG07-NATIVE-HTTP-FIXTURE-SHUTDOWN-FU-20261121-C.md — repeated fixture, socket and keep-alive cleanup.

Their scopes were checked against the canonical prompt catalog. The already queued native WHATWG body-cancel prompt was intentionally not duplicated. **None of these three prompts was published to the OCP catalog or dispatched.** The active projmgrauth tool surface exposes OCP prompt catalog read/search/get and prompt composition, plus task create/transition/read; it does not expose a catalog create/publish action or the dedicated ocp_task_dispatch action required by the fleet skill. ocp_task_create requires an existing catalog promptId, so it cannot admit these files as raw prompt content. The canonical chatgpt-fleet skill explicitly forbids using run_workspace_command for dispatch and requires the dedicated OCP tools; no shell or browser workaround was attempted. Exact blocker: missing catalog-publish and OCP-dispatch operations in the available authenticated connector surface, not fleet capacity. The three executable prompt files are preserved for canonical publication/dispatch once those operations are available.
