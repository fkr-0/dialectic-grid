# DG07 reader native HTTP 429 parity follow-up

Identity: `DIALECTIC-GRID-PROMPT-READER-NATIVE-PARITY-20261120-20261120-5DAF9A` / `DG07-READER-NATIVE-PARITY-FU-20261120-B`.

## Provenance and scope

Pinned candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (baseline declared `25b4265`). `web/analysis.mjs` lines around 628–635 use `excerpt(await response.text(), 240)` in an inner catch that drops body-reader exceptions; subsequent error is always `AI endpoint failed with HTTP ${response.status}` plus any successfully read detail. Outer catch only maps *escaping* `AbortError` to `AI endpoint timed out`. This fixture tests exactly that reader/classification seam with native Node `Response` and `ReadableStream`, without socket/browser. It does not call the actual provider function or establish full fetch timeout lifecycle parity.

The requested parent `docs/release-review/07-abort-fu-reader-cancel.md` and its fixture were **absent** from the checkout when inspected (`rg --files docs/release-review | rg 'reader|07-'` returned neither). Parent comparison thus remains unverified. No source files, Git refs or CI were changed; this new untracked proof artifact resides in the checkout rather than an actual isolated Git worktree, which remains a scope limitation because Git mutation was forbidden.

## Reproduction

- Runtime: Node `v26.13.1`
- Command: `node docs/release-review/07-reader-native-parity-fu.test.mjs`
- Exit: `0`
- Fixture SHA-256: `833bd878c8220aab299624686965b0a51d6db4ec7b3e31f891309e1b52385d08`

Exact stdout in execution order:

```text
node=v26.13.1
text |  | Error: AI endpoint failed with HTTP 429: quota exceeded
manual-error |  | Error: AI endpoint failed with HTTP 429
delayed-error | abort | Error: AI endpoint failed with HTTP 429
abort-aware | abort | Error: AI endpoint failed with HTTP 429
abort-ignoring | abort | Error: AI endpoint failed with HTTP 429: late body
```

Stderr: empty. Each case asserts HTTP 429 classification.

## Interpretation

1. A successful native body read retains text (`quota exceeded`).
2. Immediate `controller.error(Error)` and asynchronously delayed `controller.error(Error)` both reject `response.text()`; inner catch discards rejection and final error is plain HTTP 429, matching an injected `response.text()` rejection *by code-path inference* (not yet direct injected fixture measurement).
3. Aborting the separate controller is not intrinsically connected to an already constructed native `Response` body. Abort-aware stream manually errors and yields plain HTTP 429. Abort-ignoring stream still finishes reading `late body` after abort and yields HTTP 429 with details.
4. Hence the outer `AbortError` classifier does not see native body-read `AbortError` when the inner catch swallows it. This does not establish behavior of actual network `fetch`, which may implement signal propagation independently.

## Focused remaining checks

- Run direct injected `response.text()` throws/rejections, including named `AbortError`, beside native equivalents, and compare exact phase ordering.
- Test a never-settling abort-ignoring stream under a bounded subprocess watchdog: inner body read can stall past provider timeout.
- Recover parent reader-cancel fixture and compare same Node runtime / candidate to avoid false equivalence claims.
