# DG07 getter failure report-preservation follow-up

## Scope and pinned inputs

- Canonical OCP task: `DIALECTIC-GRID-DG07-GETTER-REPORT-FALLBACK-FU-20261120-65C8EE-20261120-8521CB`
- Parent snapshot: `DIALECTIC-GRID-GETTER-SNAPSHOT-20261120-65C8EE`
- Host-only; fake fetch only; no network, browser, device, push, CI, or deployment.
- Baseline commit: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate commit: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Candidate worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-f32d2bd2` (clean at open; source checkout's 16 pre-existing dirty paths were not touched).

## Source evidence

Candidate `web/analysis.mjs` SHA-256:

```
3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9
```

Baseline `web/analysis.mjs` SHA-256:

```
9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c
```

Relevant candidate lines (source line numbers):

- `482-484`: `analyzeGrid` validates the snapshot and computes all local cells before the provider call.
- `486-523`: creates the report, including grid metadata, totals, summary, local cell findings, and `semanticProvider: null`.
- `525-528`: provider access and invocation are inside the try boundary. The property `provider.analyze` is read once for `typeof` and again for invocation.
- `529-534`: failures null out `semanticProvider`, set a generic `providerError`, and switch the engine mode to `local`.
- `536`: returns the report.

Relevant baseline lines:

- `477-519`: same local report is assembled before provider execution.
- `520-523`: provider validation and invocation are not inside a catch; provider failures reject `analyzeGrid` and there is no fallback report.

The candidate's response-read path is in `createOpenAICompatibleProvider`: it prefers `response.text()` when the observed property is callable, otherwise falls back to `response.json()`. This makes the `text` getter observable twice: once in the `typeof` test and again when invoking it. The new catch in `analyzeGrid` is what preserves the already-built local report for failures occurring in that provider method.

## Isolated tests

Added only `tests/07-getter-report-fallback-fu.mjs` for this task's implementation evidence. SHA-256:

```
57a03dbf66173c5d6a3c42e458535f8b89d5e4c1586271a50b7b6af7df1c5516
```

The test corpus contains nine fallback-preservation cases plus one intentionally adversarial catch-boundary case:

| Case | Candidate accessor/method calls | Candidate result |
|---|---:|---|
| `text` getter returns function then `undefined` | fetch=1, textGet=2, jsonGet=0 | local report preserved |
| throwing `json` getter after non-callable `text` | fetch=1, textGet=1, jsonGet=1 | local report preserved |
| both `text` and `json` non-callable | fetch=1, textGet=1, jsonGet=1 | local report preserved |
| throwing `text` getter | fetch=1, textGet=1, jsonGet=0 | local report preserved |
| rejecting `text()` method | fetch=1, textGet=2, jsonGet=0 | local report preserved |
| rejecting `json()` method | fetch=1, textGet=1, jsonGet=1 | local report preserved |
| provider `analyze` getter changes function to `undefined` | analyzeGet=2, analyzeCall=0 | local report preserved |
| throwing provider `analyze` getter | analyzeGet=1, analyzeCall=0 | local report preserved |
| rejecting provider `analyze()` method | analyzeCall=1 | local report preserved |
| rejected object has a throwing `name` getter | analyzeCall=1 | **not preserved; catch itself rejects** |

For the nine preservation cases, tests compare the candidate report with `analyzeGrid(snapshot)` for the same pinned module and fixed timestamp: `grid`, `totals`, `cells` (including fallacy and structure findings), `summary`, generated time, engine identity/version, and local engine mode. They also require `semanticProvider === null`, a generic `providerError`, and absence of provider-private sentinel strings from the serialized report.

The tenth case records a real remaining limit. Candidate line 532 reads `error?.name` inside the catch. A rejected object whose `name` getter throws escapes the catch, so no local report is returned. This is not a raw provider error copied into the report; it is a catch-handler failure that prevents report preservation. The scope is review/tests only; no implementation change was made.

## Commands and results

Candidate:

```sh
node --test tests/07-getter-report-fallback-fu.mjs
```

Result: exit 0; 10 tests, 10 passed, 0 failed. The nine preservation assertions all compare against local-only output.

Baseline:

```sh
git show 25b4265:web/analysis.mjs > /tmp/dg07-analysis-baseline.mjs
ANALYSIS_MODULE=file:///tmp/dg07-analysis-baseline.mjs EXPECT_LEGACY_REJECTION=1 \
  node --test tests/07-getter-report-fallback-fu.mjs
```

Result: exit 0; 10 tests, 10 passed, 0 failed. In baseline mode the first nine cases assert that provider failures reject rather than returning a report; the tenth confirms the same hostile rejection-object boundary. Baseline's HTTP-compatible provider reads `json()` directly, so its observed text getter count is zero in those response cases. Baseline accessor counts are asserted separately from candidate counts.

No real fetch implementation is invoked. The fake fetch call count is one in every HTTP transport case; no test makes a network request.

## Findings

1. Candidate `7f07e44` changes provider failure handling materially: all nine normal/adversarial accessor and rejection cases return the local report, while the baseline rejects and loses it.
2. Local report preservation is exact for the asserted user-visible structures across the full 2×2 snapshot, including metadata and cell findings.
3. Provider exception messages are not copied into `providerError` or the serialized report; the candidate uses a fixed generic message (with timeout classification for AbortError).
4. Candidate reads `provider.analyze` twice. A stateful getter that returns a callable then `undefined` is caught and falls back, but the duplicate access is observable and remains worth considering.
5. Candidate line 532 is a catch-boundary hazard: a rejected object with a throwing `name` getter causes the catch block itself to throw. Follow-up needed if arbitrary thenables/proxies/rejection objects are in the threat model.
6. No implementation changes were made.

## Changed-path evidence

Expected candidate worktree changes are limited to:

- `tests/07-getter-report-fallback-fu.mjs`
- `docs/release-review/07-fu-getter-report.md` (this report)

The source `web/analysis.mjs` is unchanged. The original checkout remains untouched. Three additional independently scoped follow-up prompts are preserved outside tracked source under `.ws-bridge/operator-prompts/`:

- `DIALECTIC-GRID-DG07-RESPONSE-BODY-ACCESSOR-FU-20261121-A.md` — SHA-256 `b4105b315765dff4d5828d49ebe51eeb10f547a718d9f41f91483b1afd3fe1b8`.
- `DIALECTIC-GRID-DG07-ERROR-NAME-GETTER-FU-20261121-B.md` — SHA-256 `61377ea19b61d23dd4ec363dd18b0d5c7a4d0a9d33a6d44a1d9bb028fe66db2d`.
- `DIALECTIC-GRID-DG07-REPORT-SERIALIZATION-PARITY-FU-20261121-C.md` — SHA-256 `82750fa75e7affec5bafc7ebbffdd9e439fc89ec67d4ee42e45a013a1112c4a1`.

These are fully written, uniquely identified prompt drafts, not delivered OCP tasks. No actual child dispatch was performed in this turn. The exposed authenticated tool surface has `ocp_prompt_catalog` (read/search) and `ocp_prompt_compose` but no catalog-create capability and no `ocp_task_dispatch` operation; the prompt catalog search for this scope returned zero entries. The documented `exec_command` wrapper failed with exact error `Tool exec_command not found`. The Fleet skill explicitly prohibits using `run_workspace_command` for dispatch/status/fleet operations, so it was not used as a workaround; there were no browser clicks or legacy queue files.

The pre-existing parent task's own delivery history supplies an additional concrete capacity blocker: its first native attempt `eb090eeb19ed4dd5afc0714040aa369f` was refused before delivery because fleet `chatgpt/0` required one safe target removal but zero non-active targets were proven recyclable. Its supplied second attempt `de4e841ce1f44347b3127d9033ac7d4b` was accepted and transitioned to running, but OCP reconciliation later closed it `blocked_retriable` with `browser tab complete but no worker checkpoint found`. This agent independently verified artifacts and has now prepared the exact checkpoint; child prompt registration/delivery still needs a functioning native catalog-create/dispatch surface and safe fleet slot.
