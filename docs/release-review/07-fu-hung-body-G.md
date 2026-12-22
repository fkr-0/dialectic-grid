# DG07-RACE-HUNG-BODY-G-20261121

- OCP: `DIALECTIC-GRID-DG07-FU-RACE-HUNG-BODY-G-20261121-20261121-A5509D`
- Parent: `DIALECTIC-GRID-20261121-DG07-LISTENER-ABORT-AFTER-RESOLUTION-F-20261121-47C4B8`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Host-only, fetch injected; no production edit or provider contact.

## Finding

`web/analysis.mjs` awaits `response.json()` for HTTP 200 and `response.text()` for HTTP errors after fetch resolution. The timeout invokes only `controller.abort()` and does not race these reads against a deadline. Non-cooperative body promises remain pending beyond abort; the `finally` timer cleanup also remains unreachable.

The test exercises both branches with deferred bodies, asserts that the signal is aborted after 12 ms but analyze is still pending at a finite 65 ms observation, then controls late fulfillment and rejection. Never-settling bodies are never directly awaited; Promise.race watchdogs keep node --test finite. Late successful JSON still fulfills; late error text appears in HTTP 503; late JSON rejection preserves its error; late HTTP text rejection falls back to status-only HTTP 429. Cooperative AbortError still maps to the timeout error.

**Expected current deficiency:** green tests prove that abort alone does **not** guarantee a bounded post-fetch body deadline. **Future fix:** enforce absolute-deadline race for json/text (including JSON-only fakes), safely detach abort listeners, observe late rejection, and ensure cancellation itself cannot hang. Acceptance should invert the pending assertions to bounded timeout settlement while retaining HTTP status policy.

Verification: `node --test docs/release-review/07-fu-hung-body-G.test.mjs`.
