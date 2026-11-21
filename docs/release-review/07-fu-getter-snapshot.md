# DG07 getter snapshot falsification

- OCP task: DIALECTIC-GRID-GETTER-SNAPSHOT-20261120-65C8EE
- Parent: DIALECTIC-GRID-DG07-DUAL-FU-GETTER-BOUND-20261120-A-20261120-33F1AA
- Baseline: 25b4265; independently inspected candidate: 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5.
- Isolation: /home/user/.ws-bridge/worktrees/dg07-getter-snapshot-65c8ee (detached); original main unchanged.
- Prior evidence: /home/user/.ws-bridge/worktrees/dg07-getter-bound-33f1aa/docs/release-review/07-fu-dual-getter-binding.md.
- Scope: successful-response getter snapshot and json fallback. No source implementation changes.

## Source verification

At web/analysis.mjs:638-640 candidate uses
`typeof response.text === "function" ? await response.text() : JSON.stringify(await response.json())`.
The text property evaluation occurs twice, one for typeof and one for selected invocation.
JSON fallback property is read only once (direct invocation). At web/analysis.mjs:629-636, non-OK response follows a separate text() branch. The provider catch is lines 642-648; analyzeGrid fallback local preservation is lines 482-534.

## Fake-fetch results

Command: `node --test tests/getter_snapshot_evidence.mjs` — exit 0, 1 suite, 1 passed, 0 failed (10 case assertions).

| Case | Text getter reads | JSON getter reads | text calls | json calls | Observed |
|---|---:|---:|---:|---:|---|
| plain text | 0 | 0 | 1 | 0 | success |
| text getter stable | 2 | 0 | 1 | 0 | success with double read |
| text getter function then undefined | 2 | 0 | 0 | 0 | TypeError: response.text is not a function |
| text getter changed identity | 2 | 0 | 1 | 0 | second function invoked, success |
| json plain fallback | 0 | 0 | 0 | 1 | success |
| json getter stable | 0 | 1 | 0 | 1 | success |
| json getter throws | 0 | 1 | 0 | 0 | getter exception |
| both noncallable | 0 | 0 | 0 | 0 | TypeError: response.json is not a function |
| text getter throws | 1 | 0 | 0 | 0 | getter exception |
| nonfunction text, json getter throws | 0 | 1 | 0 | 0 | getter exception |

The value 0 for plain methods means no instrumented accessor getter, not zero property reads. For changed identity the test returns an invalid first method and valid second method, demonstrating that invocation uses the second getter result.

## Minimal contract / disposition

**Falsified**: exactly-once selection of text accessor on successful response. A stateful getter can cause a failure after a callable first read. Receiver-preserving one-time capture is the minimal corrective contract: capture `const textMethod = response.text`; if callable invoke `textMethod.call(response)`; else read `const jsonMethod = response.json` once, invoke with response receiver if callable, otherwise produce a controlled provider failure. A throwing accessor must be treated as provider failure, with local analysis preserved. Do not confuse the successful response branch with the non-OK HTTP path.

No change was made to web/analysis.mjs. Detailed integration and HTTP-error checks are delegated below.

## Follow-up dispatch / fail-closed evidence

Canonical command:
`chatgpt-ops run prompts/dg07-getter-http-error-fu-20261120-65c8ee.md prompts/dg07-getter-receiver-identity-fu-20261120-65c8ee.md prompts/dg07-getter-report-fallback-fu-20261120-65c8ee.md --project dialectic-grid`

- HTTP-error followup: operator returned `sent be78b @projmgrauth -> running`. Receipt is not completion; follow-up report must be inspected.
- Receiver/identity followup: dispatch rejected by ABC RPC; window 774437957 needs one safe target removal, zero non-active targets proven recyclable.
- Report-preservation followup: same fail-closed ABC RPC rejection.
- No cleanup, tab recycling, retry, or alternative browser transport attempted.
- The three uniquely identified executable prompt files remain under isolated `prompts/`.

## Exact artifact hashes

- tests/getter_snapshot_evidence.mjs: 4a2a21d3221280461836a8adc649beaf1ddf8d503c8c50df938e966a19ae7e67
- prompts/dg07-getter-http-error-fu-20261120-65c8ee.md: ddd933ff4b3e7101633b7cc2debc7cdea6c1fed9a256ad2c9a42d3d405d12de9
- prompts/dg07-getter-receiver-identity-fu-20261120-65c8ee.md: ebb1209686f27439acacb365e92dff08aa459612a87dffca5fd28c4e32ac8e14
- prompts/dg07-getter-report-fallback-fu-20261120-65c8ee.md: 8521cb5c410ae5d7961ebf36e0a8132aa1dd898441bc6faba6d6b34bca3a099c

No remote network, browser, device, push, CI, deploy or source edits.
