# DG07 cancellation settlement and listener lifecycle oracle

Identity: DG07-UTF8-ORACLE-FU-CANCEL-20261121-A; parent OCP DIALECTIC-GRID-11-20261121-325465.

## Scope and evidence

Inspected web/analysis.mjs at current checkout and sibling docs/release-review/07-reader-native-parity-fu.test.mjs. No shared code changed. Existing HTTP error path awaits response.text() under a timer that merely aborts the fetch signal; no explicit body reader cancellation, no timeout race and no application AbortSignal listener. Thus an abort-ignoring error body can hang indefinitely. This is a local deterministic oracle, not a network/browser proof or implementation fix. The readUntilEnd helper in the test is a *proposed behavior model*, not source code under test.

## Test transcript

Command: node --test docs/release-review/07-fu-utf8-cancel-lifecycle.test.mjs

Result: 8 tests, 8 pass, 0 fail; duration approximately 186 ms. Observed current provider still pending 35 ms after a 5 ms abort timeout. Proposed model settles on hanging read/cancel, throwing/rejecting cancel, pre-created reader abort, factory-time abort, late read resolution, and normal EOF. Counts: cancellation exactly once on abort; listener additions/removals 1/1 where registered, 0/0 when pre-aborted. No production fixes or external calls.

## Bounded repair design

1. Create the timeout controller and register abort listener before initiating body reads; check signal.aborted both before reader creation and immediately after attaching listener to eliminate the creation gap.
2. Compete *every* fetch, read and relevant decode/parse await with a rejected abort promise; do not await a possibly hanging reader.cancel() on the critical path. Invoke cancel at most once; contain synchronous throws and asynchronous rejection, avoiding unhandled rejections.
3. Ensure abort dominates any late read completion; remove the same listener in finally on all paths; clear timer in the provider outer finally. Keep success/error status diagnostics stable and preserve original failure when cancellation also fails.
4. Define whether cancellation is best-effort and how long background cleanup may persist. Never claim native transport release merely because an application promise settled.
5. An independent independent scheduler should test the microtask race where abort fires between the initial check and first read, including read() sync throws and fetch() that ignores abort. Prevent background unhandled promise rejection and inspect post-abort reader lock handling. Add real provider integration tests after source patch.

## Gate

Current provider: **FAIL** bounded timeout settlement for abort-ignoring body. Model: **PASS** for enumerated cases. Exact code deployment remains unverified; no shared source edits.
