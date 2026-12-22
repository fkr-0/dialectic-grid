# DG07 Proxy receiver and revocable accessors — independent fake-fetch audit

- OCP: `DIALECTIC-GRID-PROXY-RECEIVER-20261120-D0288C`
- Parent: `DIALECTIC-GRID-DG07-DUAL-FU-GETTER-BOUND-20261120-A-20261120-33F1AA`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`; verified candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Execution: host-only Node v26.13.1, fake fetch, no network or browser; detached worktree `/tmp/dg07-proxy-receiver-d0288c`, source untouched.
- Prior evidence consulted in the existing isolated worktree `/home/user/.ws-bridge/worktrees/dg07-getter-bound-33f1aa/docs/release-review/07-fu-dual-getter-binding.md`; absent from main checkout.
- Adjacent children already present in worktree inventory include getter-bound, getter-HTTP-error, getter-snapshot, JSON-adapter and report-sink lanes. Do not duplicate these.

## Exact verified source selection

Candidate `web/analysis.mjs:629-648` checks `response?.ok`; on a non-OK result it calls `response.text()` directly, then accesses `response?.status`. On OK it selects:

```js
const raw = typeof response.text === "function" ? await response.text() : JSON.stringify(await response.json());
```

The `typeof` guard and call evaluate `response.text` independently. JavaScript's ordinary method call maintains the base as `this`: target for native access and Proxy for proxy access. A bound function overrides that receiver. The `await fetchImpl(...)` also probes `then` on a Proxy response during promise assimilation.

## Ten executed fake-fetch cases

All cases called the actual candidate `createOpenAICompatibleProvider().analyze(...)`. The listed event sequence is exact. `get:text` marks an inherited accessor; `trap:...` marks a Proxy `get` trap; `call:...:target|proxy` identifies the method receiver. No live requests were issued.

| Case | Outcome | Event sequence (in order) |
| --- | --- | --- |
| Native inherited accessor | success | `get:text → get:text → call:text:target` |
| Proxy inherited accessor | success | `trap:then → trap:ok → trap:text → get:text → trap:text → get:text → call:text:proxy` |
| Proxy with native-only receiver | error: receiver mismatch | `trap:then → trap:ok → trap:text → get:text → trap:text → get:text → call:text:proxy` |
| Proxy JSON fallback | success | `trap:then → trap:ok → trap:text → get:text → trap:json → call:json:proxy` |
| Native JSON fallback | success | `get:text → call:json:target` |
| Proxy revoked before response inspection | error: Cannot perform 'get' on a proxy that has been revoked | no fixture trap events (revocation blocks before trap) |
| Proxy revoked on second text accessor | error: revoked on second text read | `trap:then → trap:ok → trap:text → get:text → trap:text → get:text` |
| Proxy with bound native method | success | `trap:then → trap:ok → trap:text → get:text → trap:text → get:text → call:text:target` |
| Proxy inherited accessor throws | error: getter failure | `trap:then → trap:ok → trap:text → get:text` |
| Proxy HTTP-error branch | error: AI endpoint failed with HTTP 503: diagnostic | `trap:then → trap:ok → trap:text → get:text → call:text:proxy → trap:status` |

**Observed risk:** Native `Response` methods require a compatible internal receiver. A Proxy wrapping a native Response can fail brand checks on `proxy.text()` even while `target.text()` succeeds; our receiver-sensitive fake explicitly demonstrated the receiver distinction, but did **not** execute a native Response wrapped by Proxy. The second access also creates a genuine revocation/reentrancy window. The JSON fallback evaluates `json` only once, but invokes with Proxy receiver. The HTTP-error branch accesses `text` once without a callable check and then `status`.

**Proposed contract for review only:** Capture `text` once; select and invoke with an explicitly specified receiver; do not assume that `text.call(proxy)` can pass native Response brand checks. If transparent Proxy wrappers need to be supported, the transport must expose an unwrapped target or an already-bound method — it cannot generally discover the target from an arbitrary Proxy. Define expected error behavior and invariant local-report retention for throwing/revoked accessors. No implementation edits made.

## Commands and evidence

- `git rev-parse HEAD` → `25b4265de3afcd0847f22a4fe389b73e6662857a`
- `git show --stat --oneline 7f07e44` → verified candidate change to `web/analysis.mjs`.
- `git worktree add --detach /tmp/dg07-proxy-receiver-d0288c 7f07e44` → success.
- `git show 7f07e44:web/analysis.mjs | sed -n '555,675p'` → selection verified.
- `node --input-type=module -e '<ten-case inline fake-fetch harness>'` → exit 0; ten JSON evidence rows shown above.
- `git status --short` in main before review → existing untracked files; no modifications to main source.

## Three distinct follow-up OCP prompt specifications

The special campaign requires three actual operator dispatches. They have **not** been dispatched in this review: this task owns only the present report and isolated evidence, while standard `chatgpt-ops run` admission requires three distinct durable prompt files outside that ownership. These are ready-to-materialize, exact, non-overlapping prompt definitions for authorized operator admission; **do not falsely count them as sent**. Every prompt must include the recursive contract supplied in the parent dispatch verbatim.

### DG07-PROXY-NATIVE-BRAND-FU-20261121-A

- Goal: Independently probe native `Response` and `ReadableStream` methods through transparent Proxy, bound-method Proxy, and unwrapped target with fake-fetch only.
- Ownership: isolated tests/evidence `docs/release-review/07-fu-proxy-native-brand.md`; never implementation source.
- Acceptance: >= 8 Node fake-fetch cases; record exact error names, receiver identity, one-shot body consumption; compare `Response.prototype.text.call(proxy)`, `target.text()`, `target.text.bind(target)`; inspect existing OCP children before dispatch; artifact SHA-256 and checkpoint.
- No network, browser, device, push, CI, deployment, cleanup, byte-budget, timeout, Unicode, multipart, or status-normalization work.

### DG07-PROXY-TRAP-ORDER-FU-20261121-B

- Goal: Falsify response thenable assimilation and inherited getter reentrancy ordering with distinct `get` trap and accessor logs, including trap throwing and Proxy revocation.
- Ownership: isolated tests/evidence `docs/release-review/07-fu-proxy-trap-order.md`; no source edits.
- Acceptance: >= 10 fake-fetch fixtures; full trap order for then/ok/text/json/status; distinguish rejection during Promise assimilation vs within analyze; check local-report fallback via `analyzeGrid`; artifact hash and checkpoint.
- No network, browser, device, push, CI, deployment, cleanup, byte-budget, timeout, Unicode, multipart, or status-normalization work.

### DG07-PROXY-JSON-RECEIVER-FU-20261121-C

- Goal: Independently test JSON-only Proxy responses with inherited accessors, receiver-sensitive `json()`, revocation and getter mutation; distinguish the JSON fallback from text preference.
- Ownership: isolated tests/evidence `docs/release-review/07-fu-proxy-json-receiver.md`; no implementation edits.
- Acceptance: >= 8 fake-fetch fixtures; exact trap counts/order; assert local-report retention upon JSON getter or invocation rejection; compare native target, Proxy, bound and revoked; artifact SHA-256 and checkpoint.
- No network, browser, device, push, CI, deployment, cleanup, byte-budget, timeout, Unicode, multipart, or status-normalization work.

## Limitations

Fixture-driven evidence only. No native `Response` Proxy execution, no in-browser test, and no direct provider traffic. The inherited accessor fixtures are intentionally adversarial and establish evaluation order, not real-world prevalence. Three follow-ups remain unadmitted because creating their durable prompt files would exceed the specifically permitted owned path.
