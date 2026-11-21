# DG07 C1 — handler reentrancy and stale report sink

- OCP: `DIALECTIC-GRID-DG07-HISTORY-STALE-SINK-HANDLER-REENTRANCY-20261-20261121-C1C901`
- Scope: host-only, pinned baseline `25b4265`; candidate `7f07e44` is an untested comparison target, **not** a result of this harness.
- Source: `web/app.mjs` is read-only; no browser, GPU, network, app source edit, deployment or push.
- Replay: `node docs/release-review/07-fu-history-handler-reentrancy.test.mjs`
- Machine evidence: `07-fu-history-handler-reentrancy.results.json` (11 passing cases).

## Observed

The harness extracts the actual `runAnalysis`, `exportAnalysisJson` and
`exportAnalysisMarkdown` function bodies from `web/app.mjs`, evaluates them
with deterministic deferred `analyzeGrid` promises, and stubs only the
workspace, provider, rendering, status and download boundaries. Thus the
handler logic is executed, but the real DOM and native event dispatch are not.

| Cases | Resolution order | Observed final sink |
| --- | --- | --- |
| 2 pending | 0→1, 1→0 | R1, R0 respectively |
| 3 pending | 012, 021, 102, 120, 201, 210 | R2, R1, R2, R0, R1, R0 respectively |
| 3 pending, reject 0 | 0→2→1 | R1; failed run does not clear sink |
| 3 pending, reject 1 | 2→0→1 | R0; late failure leaves prior success |
| no report | direct JSON/Markdown exports | zero downloads |

Every successful completion installs its own returned report object in
`analysisReport`, even if another run began later. Each completed run enters
`finally` and sets `#run-analysis.disabled = false` while the other deferred
promises may still be pending. After the first successful completion, rendering
enables both exports. They consume the *current* sink, and JSON and Markdown
called consecutively use the very same report-object reference. The per-step
button/export states and object identities are in machine evidence.

## Proven limitation and inference

The disabled property is an *interface state*, not an in-function mutex.
Direct `runAnalysis()` calls continue to start fresh promises even when the
button is disabled. The tested function itself never checks `button.disabled`.
This proves handler-level reentrancy, **not** that a user can perform two
ordinary native clicks while the button remains disabled. Real browser event
dispatch, queued trusted clicks, accessibility activation, synthetic
`dispatchEvent`, and programmatic `.click()` are outside this host-only
test. A native disabled button normally suppresses user activation; this
expectation is an inference, not a measured finding here.

The latest **completion** dominates the report sink, not the latest *start*.
If R2 begins last but R0 completes last, R0 becomes visible/exportable.
Consequently chronology can produce stale output under direct reentry.
No claim is made that the baseline UI naturally creates three in-flight runs
using ordinary clicks.

## Integrity

- `web/app.mjs` SHA256: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`
- Extracted handler slice SHA256: `59d7633fa0ab2b7c227bcc6d03062388caee579e5a32fd3a9799664f3503b97c`
- Harness SHA256: `6d7ac87597fbdecaa6c3212dd322168f1e899d619e3f39c2cfef034d3781eba1`
- Results JSON SHA256: `315087ebcb0d3c0ccdfbc824892bdaeecc5ac77fe2eef391b382ec655c88e396`

## Follow-up seams (no source ownership here)

1. Independent falsification of the harness against literal handler extraction and microtask ordering.
2. Baseline-versus-candidate latest-start arbitration comparison with all permutations; no edits to either implementation.
3. Host-only stub EventTarget/click chronology that distinguishes direct handler invocation from synthetic and trusted UI activation without claiming browser fidelity.

## Operator dispatch (2026-11-21)

Three distinct immutable OCP follow-ups were admitted by the native operator,
but **none was delivered**: each `chatgpt-ops run` attempt returned
`ABC RPC remote error: no free live slot in fleet chatgpt`.
No slot cleanup, browser action or transport retry was attempted.

| Unique OCP identity suffix | Prompt | SHA256 |
| --- | --- | --- |
| `9A1-PROMPT-20261121-C928BD` | `07-fu-history-handler-reentrancy-9a1.prompt.md` | `c928bdec3b8c61cc269cd0e6ed7d9d73a56520adeacb60214cc967e08aee3456` |
| `9A2-PROMPT-20261121-CECF0E` | `07-fu-history-handler-reentrancy-9a2.prompt.md` | `cecf0e3d650a19795374f9b7442e08a353208c7fbed6737f86eab3cfee40b52c` |
| `9A3-PROMPT-20261121-1E3F02` | `07-fu-history-handler-reentrancy-9a3.prompt.md` | `1e3f02e4669d35132d30702695fee7d9c5e191a08129b086dc584f8a92e03f6c` |
