# DG07-BODY-ACCESSOR-REREAD-20261121-A — stateful text accessor re-resolution

## Result

**PASS — 6/6 tests**

The candidate evaluates the accessor twice on the selected-text path:

1. The first read is used only by `typeof response.text === "function"`.
2. When callable, the expression `response.text()` performs a second property read and invokes that second read's result.
3. The call reference remains based on `response`, so a callable returned by the second getter is invoked with `this === response`.
4. The first callable is never invoked when the second getter returns another value.

The baseline success path does not read `text`; it reads `response.json()` once.

## Pinned source provenance

Only `web/analysis.mjs` bytes retrieved with `git show <commit>:web/analysis.mjs` were imported by the test. The test computes SHA-256 before materializing each module into a temporary directory for Node's ESM loader; the temporary directory is deleted after import.

| Source | Commit | SHA-256 | Relevant source lines |
|---|---|---|---|
| Baseline `web/analysis.mjs` | `25b4265de3afcd0847f22a4fe389b73e6662857a` | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` | 627–628: success path calls `response.json()` |
| Candidate `web/analysis.mjs` | `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` | 638–642: compatibility comment, `typeof response.text`, second-read call, JSON parse |

The candidate's second property read is at line 639, specifically in `await response.text()`. Its first read is also on line 639, inside the `typeof` condition. The baseline's successful JSON-only branch is at lines 627–628.

## Deterministic observations

All cases used an `ok: true` response, an injected fetch implementation, a five-second timeout, and no network access. The test records the exact getter count, the callable selected, call count/receiver, the captured AbortSignal and the observed rejection.

| Case | `text` gets | Selected value / method | Calls and receiver | Original → final error | `signal.aborted` |
|---|---:|---|---|---|---|
| Stable getter control | 2 | Same callable returned on reads 1 and 2 | Callable called once; `this === response`; no arguments | none → none | false |
| Mutating getter | 2 | Second callable selected; first callable ignored | First: 0 calls. Second: 1 call with `this === response`; no arguments | none → none | false |
| Second read returns number | 2 | Number `23` selected, invocation attempted | Neither first callable nor a returned method is called; the call expression's base remains `response` | `TypeError: response.text is not a function` → same propagated TypeError tuple | false |
| Second read returns undefined | 2 | `undefined` selected, invocation attempted | First callable: 0 calls; no selected callable to enter | `TypeError: response.text is not a function` → same propagated TypeError tuple | false |
| Second getter read throws | 2 | First read callable; second getter throws before method invocation | Neither callable body is entered | `Error: second accessor read exploded` → the identical Error object and tuple | false |
| Baseline JSON control | 0 | `response.json()` | JSON method called once with `this === response` | none → none | false |

### Error-origin distinction

A second-read getter throw is observably different from a first-read access failure: the getter count is exactly two, and the rejection is the exact sentinel Error thrown only on read two. This suite deliberately does not repeat the parent's first-read-getter-throws case.

For the number and undefined variants, the getter itself does not throw. The JavaScript method invocation fails after the second read with a TypeError. The provider's catch block rethrows non-`AbortError` values unchanged; the final rejection therefore retains the TypeError name/message. The second-read getter's sentinel Error is likewise rethrown by identity. None of these cases aborts the request signal.

## Test execution

```text
$ node --version
v26.13.1

$ node --test tests/07-body-accessor-reread-followup.mjs
tests 6
pass 6
fail 0
exit 0
```

The exact command completed with exit code `0` on Node `v26.13.1`.

## Scope and limitations

- No production source, shared tests, sibling reports, or candidate Git objects were modified.
- The isolated worktree is based on the pinned baseline commit.
- The candidate module was read from its Git object; it was not checked out or edited.
- No network, browser, device, CI, deploy, commit, push, tag, or legacy queue file was used.
- The report describes candidate behavior for accessor-backed `text` values on the successful HTTP response path only. It does not qualify timeout races, body-stream state, non-OK error-detail reads, or any provider integration beyond this branch.

## Follow-up dispatch status

Three distinct follow-up scopes were preserved as executable prompt files: (1) callable-Proxy receiver/apply-trap semantics, (2) asynchronous AbortError normalization from the second getter result, and (3) independent pinned-source/differential audit. Files: `prompts/dg07-accessor-proxy-call-semantics-20261121-b.md`, `prompts/dg07-accessor-async-abort-provenance-20261121-c.md`, and `prompts/dg07-accessor-source-differential-audit-20261121-d.md`. The active projmgrauth surface exposes catalog read, OCP task create and task transition, but no catalog-prompt create/publish operation and no dedicated `ocp_task_dispatch` operation. Fleet guidance explicitly disallows substituting shell/browser dispatch for the missing typed dispatch action. Thus these are preserved prompt files, not dispatched child tasks. The parent OCP task was verified as `running` with dispatch attempt `6f0305f74237410cbae51245f4f2336b`; canonical child delivery remains blocked pending the typed catalog-publish/dispatch capabilities.
