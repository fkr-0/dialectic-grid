# DG07 getter/receiver identity oracle

- Canonical OCP task: `DIALECTIC-GRID-DG07-GETTER-RECEIVER-IDENTITY-FU-20261120-65C8EE-20261120-EBB120`
- Parent: `DIALECTIC-GRID-GETTER-SNAPSHOT-20261120-65C8EE`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Scope: host-only, isolated worktree, injected fake fetch only. No network/browser/device activity, implementation edits, CI, push, tag, or deployment.

## Finding

The method receiver is ordinarily preserved by JavaScript's member-call expression, including an inherited method and a Proxy-backed method. A bound function retains its explicit bound receiver, regardless of the receiver supplied at the call site. An accessor getter is evaluated with the response object (or Proxy) as `this`.

The candidate nevertheless violates a stricter and important method-binding invariant on the successful text path: it reads `response.text` twice.

Candidate `web/analysis.mjs:638-642`:

```js
const raw = typeof response.text === "function"
  ? await response.text()
  : JSON.stringify(await response.json());
```

The `typeof` expression performs one property Get; the member-call performs a second. The first function value is discarded. An inherited getter or Proxy get trap consequently runs twice, and an identity-changing getter can return method A on the first lookup and method B on the second; only B is invoked. This is not a `this`-binding loss for ordinary function values: the invoked second function receives the response receiver. It is an accessor-identity / duplicate-get defect.

Baseline `25b4265` successful path at `web/analysis.mjs:627-628` reads `response.json` once and invokes that captured property as a member call. In the eight shared JSON receiver cases below, baseline and candidate agree.

The precise invariant for accessor-based transport methods is:

1. Perform exactly one property Get for the selected method.
2. Evaluate that property getter with the response object as receiver (native response, derived object, or Proxy as appropriate).
3. Retain the returned function value; do not re-read the property to call it.
4. Invoke the retained function with the original response receiver as `this` (for example `Reflect.apply(method, response, [])`).
5. A bound function keeps its own bound `this`; the call-site receiver must not override its internal binding.
6. Fallback selection (`text` unavailable/non-callable → `json`) must not accidentally read either method property more than once.

## Oracle and results

Created `tests/web_getter_receiver_identity.mjs`: 13 fake-fetch cases with explicit per-test fetch, getter, Proxy property-get and method counters.

| Test group | Baseline 25b4265 | Candidate 7f07e44 | Observation |
|---|---:|---:|---|
| JSON own data method | pass | pass | one invocation; `this === response` |
| JSON inherited prototype method | pass | pass | derived response is receiver |
| JSON inherited getter + method | pass | pass | one getter and one method invocation |
| JSON bound method | pass | pass | explicit bound receiver retained |
| JSON Proxy get trap + method | pass | pass | one get trap; method receiver is Proxy |
| JSON identity-changing getter | pass | pass | single returned function invoked |
| JSON non-callable value | pass | pass | rejected; no fetch retry |
| JSON throwing method | pass | pass | one invocation; response receiver |
| text own data method | n/a | pass | one invocation; `this === response` |
| text inherited getter | n/a | **fail** | getter observed 2 times, method once |
| text identity-changing getter | n/a | **fail** | getter observed 2 times; second function invoked |
| text Proxy get trap | n/a | **fail** | get trap observed 2 times; method receiver is Proxy |
| text bound method | n/a | pass | explicit bound receiver retained |

Summary: baseline 8 passed / 0 failed / 5 skipped; candidate 10 passed / 3 failed / 0 skipped (13 total). Each fake-fetch scenario made exactly one fetch call. Method invocations were once where invoked. The three failing candidate rows each observe two text property gets, not duplicate fetches or duplicate method execution.

## Reproduction

Run from the isolated candidate worktree:

```sh
git show 25b4265:web/analysis.mjs > /tmp/dg07-analysis-baseline-25b4265.mjs
GRID_ANALYSIS_MODULE=file:///tmp/dg07-analysis-baseline-25b4265.mjs node --test tests/web_getter_receiver_identity.mjs
GRID_EXPECT_TEXT=1 node --test tests/web_getter_receiver_identity.mjs
```

- Runtime: Node `v26.13.1`.
- Baseline command: exit 0; 8 passed, 5 skipped, 0 failed.
- Candidate command: exit 1; 10 passed, 3 failed, 0 skipped.
- The intentional red assertions are falsification evidence; this was not a full `tests/web_*.mjs` aggregate run.
- Source line proof: baseline `web/analysis.mjs:627-628`; candidate `web/analysis.mjs:638-642`.

## SHA-256 evidence

| Object | SHA-256 |
|---|---|
| Baseline commit | `25b4265de3afcd0847f22a4fe389b73e6662857a` |
| Candidate commit | `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` |
| Candidate `web/analysis.mjs` | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |
| Materialized baseline `/tmp/dg07-analysis-baseline-25b4265.mjs` | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| Oracle `tests/web_getter_receiver_identity.mjs` | `2ded58f041bbbe8bbf0957f7d976b2500bd968e811f63c6263507cd40084705a` |

## Limits and next work

This is an object-level fake-fetch oracle, not a browser integration test and not a claim that native Fetch `Response.text` itself is defective. No live provider call occurred. The candidate's normal native response path is expected to expose a stable method; the proven defect is observable for accessor/proxy-based test transports and any response-like object whose method property is dynamic.

Three independently scoped follow-up prompts are preserved beside this report. Actual ChatGPT ABC OCP dispatch is not available through the current projmgrauth tool profile: the visible tools expose prompt-catalog read, task creation and transitions, but no catalog publish/create or `ocp_task_dispatch` operation. The existing canonical OCP task is already terminal/blocked_retriable after an earlier recorded pre-delivery failure. I did not simulate delivery with a lifecycle transition or use a shell/browser/legacy queue to bypass the operator. The three prompts are executable artifacts for the canonical operator to publish and dispatch when that capability is available.
