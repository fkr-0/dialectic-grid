# DG07 Reader cancel/lock follow-up

- OCP task: `DIALECTIC-GRID-PROMPT-READER-CANCEL-LOCK-20261120-20261120-5146E7`
- Parent: `DIALECTIC-GRID-DG07-ABORT-FU-READER-CANCEL-20261120-A-20261120-9E898D`.
- Baseline `25b4265`; inspected candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.
- Host-only synthetic Streams; no application source changes, network, browser, device, push, CI or deployment.
- Parent evidence located *outside original checkout* at `/home/user/.ws-bridge/worktrees/dialectic-grid-840f62cb/docs/release-review/07-abort-fu-reader-cancel.{md,fixture.mjs}`. The original checkout lacks both, so their presence is local, untracked parent evidence, not provenance from candidate Git revision.
- Existing isolated candidate worktree reused with unique filenames; no parent artifact modified.

## Reproduction

```sh
node --version
# v26.13.1
node docs/release-review/07-reader-cancel-lock-fu.fixture.mjs
# exit 0
```

Full stdout (each event ordering is compared against an explicit expected array by `assert.deepEqual`):

```text
{"name":"sync-cancel","events":["start","read:call","cancel:call","cancel:sync","read:resolve:true","cancel:resolve","release:call"]}
{"name":"async-cancel","events":["start","read:call","cancel:call","cancel:async","read:resolve:true","cancel:pending","cancel:resolve","release:call"]}
{"name":"cancel-rejection","events":["start","read:call","cancel:call","cancel:reject","read:resolve:true","cancel:reject:cancel-failed","release:call"]}
{"name":"read-rejection","events":["start","read:call","error:call","read:reject:Error","release:call"]}
{"name":"release-pending","events":["start","read:call","release:call","read:reject:TypeError"]}
{"name":"abort-close","events":["start","read:call","abort:call","signal:abort","close:call","read:resolve:true","release:call"]}
{"name":"close-abort","events":["start","read:call","close:call","abort:call","signal:abort","read:resolve:true","release:call"]}
PASS: 7 cases; no unhandledRejection; no retained stream locks
```

## Observations and assertions

1. A pending `read()` fulfills `{done:true}` following `reader.cancel()` even while an asynchronous underlying `cancel()` promise is unresolved. Thus an awaited cancellation acknowledgment can delay cleanup, but is not needed to observe the read completion in these cases.
2. A rejected underlying `cancel()` promise rejects the cancellation promise, *not* the already settled pending read. Explicitly observe the cancellation rejection.
3. Controller error rejects pending read; `releaseLock()` while reading rejects pending read with `TypeError`. Both rejection paths are explicitly consumed in the fixture.
4. A plain `AbortController.abort()` does not automatically alter an unrelated synthetic stream. The explicit ordering of abort and close matters; both sequences were exercised.
5. Every test asserts `body.locked === false` after `reader.releaseLock()`, and no `unhandledRejection` event was seen (including a subsequent `setImmediate` turn).

## Inference, not production proof

The parent fixture shows `web/analysis.mjs` currently reads error bodies through `response.text()`, catches inner `AbortError`, and can hang when the producer ignores signal abort. This fixture establishes possible reader-side cleanup ordering for a proposed refactor; it does **not** claim the application currently uses `getReader()` or that Node stream results necessarily cover browser/native fetch transports.

A robust timeout design must settle its outward promise independently of an arbitrarily slow/rejected cancellation acknowledgment; observe late read/cancel outcomes, and guard `releaseLock()` interactions. The seven cases do not test an eternally pending cancel promise, queued chunks, or actual native Response transport integration. Those are focused follow-ups.

## Follow-up seams

- Pending forever / delayed cancellation acknowledgment and release-lock lifetime.
- Queued/pre-pulled body chunks across cancellation, byte-budget accounting, and lock release.
- Native `Response` body error/close/abort race including final classification and rejection reporting.

No mutation to application code was attempted.

## OCP follow-up dispatch blocker

Three distinct self-contained prompts were preserved at `docs/release-review/prompts/prompt-reader-{cancel-forever,buffered-chunks,native-race}-5146e7.md`. The canonical `chatgpt-ops status` admission gate reported `allowed:false`, `concurrent_window_cap:0`, `worker_round_cap:0`, `resource health policy blocks admission`, and host memory **83.69%** against a **66%** ceiling (2026-11-20). Actual dispatch was not attempted while fail-closed; no child has been delivered or counted complete. Run these exact prompt files through `chatgpt-ops run ... --project dialectic-grid` after health is restored, checking catalog for existing identities first. No browser or fleet topology mutation was performed.
