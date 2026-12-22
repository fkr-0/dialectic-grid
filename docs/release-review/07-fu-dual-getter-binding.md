# DG07 dual accessor getter/binding falsification

- OCP: `DIALECTIC-GRID-DG07-DUAL-FU-GETTER-BOUND-20261120-A-20261120-33F1AA`
- Unique: `DG07-DUAL-FU-GETTER-BOUND-20261120-A`
- Baseline: `25b4265`; implementation under review: `7f07e44`
- Scope: host-only, fake fetch; source read-only; isolated detached worktree `/home/user/.ws-bridge/worktrees/dg07-getter-bound-33f1aa`.
- Adjacent existing OCP children inspected: `DIALECTIC-GRID-DG07-DUAL-FU-BODY-ONE-SHOT-20261120-B-20261120-FDF1CB` and `DIALECTIC-GRID-DG07-DUAL-FU-REPORT-SINK-20261120-C-20261120-008D9A` were running. No overlapping dispatch was attempted.

## Observed source

`web/analysis.mjs:638-642` selects text or JSON using `typeof response.text === "function" ? await response.text() : JSON.stringify(await response.json())`. JavaScript evaluates the member expression for `typeof` and again for the selected call. Lines 629-636 separately use direct `response.text()` for HTTP failures. Lines 643-648 convert abort and clear timer. The compatibility comment is at line 638.

## Reproduction

Commands (via projmgrauth workspace tool):

1. `git status --short --branch` (original root: `main` ahead four, existing untracked files; untouched).
2. `git show --stat --oneline 7f07e44`.
3. `git worktree add --detach /home/user/.ws-bridge/worktrees/dg07-getter-bound-33f1aa 7f07e44`.
4. `sed -n '1,125p' tests/web_analysis_release.mjs`.
5. `nl -ba web/analysis.mjs | sed -n '629,652p'`.
6. `node --test tests/getter_bound_review.mjs` — 10 passed, 0 failed; 84 ms test duration.

| Case | text read count | body calls | report mode | Interpretation |
|---|---:|---:|---|---|
| Plain text method | 0 getter observations | 1 text | hybrid-api | control |
| Text getter returning method | 2 | 1 text | hybrid-api | redundant property evaluation |
| Stateful getter function then undefined | 2 | 0 | local | valid first selection lost |
| Non-function text, JSON fallback | 0 getter observations | 1 json | hybrid-api | fallback works |
| JSON-only method, receiver-sensitive | 0 | 1 json | hybrid-api | fallback receiver preserved |
| Receiver-sensitive text method | 0 | 1 text | hybrid-api | ordinary method receiver preserved |
| Proxy get trap | 2 | 1 text | hybrid-api | trap invoked twice |
| Getter throws on second access | 2 | 0 | local | unnecessary exception rejects provider |
| Undefined text, JSON method | 0 | 1 json | hybrid-api | fallback works |
| Getter returns bound function | 2 | 1 text | hybrid-api | bound function still works |

Counters are test fixture observations; `0 getter observations` does **not** mean the property was not accessed in plain-property cases. All invocation counts are asserted. Local mode is the documented graceful provider-failure behavior, but the error in two cases was avoidable.

## Minimal contract adjustment (proposal only)

Capture once: `const text = response.text;` then `typeof text === "function" ? await text.call(response) : ...`. In the fallback similarly capture `const json = response.json` once and invoke `json.call(response)`; reject clearly if neither callable. This preserves receiver-sensitive methods without re-reading accessor descriptors. Do not destructure and call `text()` unbound. Define behavior for throwing getters explicitly (provider error with local analysis preserved). Review HTTP-error accessor separately because that branch is not the same typeof double-read.

## Confidence and limitations

Observed: ten executed Node fake-fetch fixtures and exact source-line evidence. Inferred: proxy/host transport side effects beyond these fixtures; browser, network provider, and other JS runtimes not tested. No implementation edits, releases, deployments, or pushes.
