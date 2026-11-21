# DG07 HTTP 400/503 non-OK error detail oracle

- OCP: DIALECTIC-GRID-DG07-HTTP-ERROR-DETAIL-ORACLE-E42D11-20261121-36ACA1
- Unique FU: DIALECTIC-GRID-DG07-HTTP-ERROR-DETAIL-FU-E42D11-A
- Parent OCP: DIALECTIC-GRID-20261121-DG07-STREAM-HTTP-PARITY-09ECB3-20261121-E42D11
- Pinned source: 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5
- Scope: this report and 07-fu-http-error-oracle-e42d11.test.mjs, no production edits.
- Source gap: docs/release-review/07-fu-stream-http-parity.md was absent in the parent checkout when inspected. Findings derive from pinned original web/analysis.mjs and tests/web_analysis_release.mjs.

## Exact source seam

- web/analysis.mjs:24-27: excerpt() normalizes all input, then slices to 240 characters; no input byte cap.
- web/analysis.mjs:525-535: analyzeGrid catches provider failures and emits generic local fallback, without original error message.
- web/analysis.mjs:607-609: timeout calls AbortController.abort(), which cannot force-settle a transport-independent text() Promise.
- web/analysis.mjs:629-636: non-OK path awaits response.text() before truncation; it places up to 240 characters in a thrown Error with status.
- web/analysis.mjs:638-642: success path similarly checks length only after full text() read, outside this scope.
- web/analysis.mjs:643-648: AbortError is converted to an internal timeout error, while the actual pending read can remain pending.
- tests/web_analysis_release.mjs:63-70: existing 503 redaction test does not test huge bodies or hanging read.

## Offline falsification

Command: node --test docs/release-review/07-fu-http-error-oracle-e42d11.test.mjs

7 tests pass: enormous HTTP 400 and 503 diagnostic strings (>2 MiB fully delivered before excerpt), absent text(), rejected text(), synchronous text() throw, stream-backed rejection, and non-abort-aware hanging text(). Public report always returns a generic sanitized providerError and preserves grid revision, local cells, totals and null semanticProvider for settling errors. For hanging text(), a 5 ms abort fires while the Promise is still pending after 40 ms; no bounded settlement is established. Direct provider.analyze() Error does include the secret-bearing excerpt: redaction is at analyzeGrid's presentation boundary, not internal exception construction.

Important nuance: this synthetic oracle demonstrates the eager string materialization path, not a measured browser heap peak, and its 40 ms bounded observation does not prove indefinite non-settlement for all transports. No live HTTP or provider was contacted.

## Recommended bounded repair seam (not implemented)

1. On !response.ok never await unbounded response.text() and never concatenate remote text to an Error. Preserve only a validated numeric status, or an allowlisted coarse classification, in internal and public errors.
2. If diagnostics are essential, use a dedicated bounded non-OK reader: at most N bytes of streamed Uint8Array chunks, cancel at the cap, race independently against a deadline, and discard contents before public reporting. Bound both bytes and time; status and a generic marker suffice to avoid any response-read requirement.
3. Use an abort-aware, race-settled helper with cleanup of timer/readers/abort listeners. Treat cancellation as best-effort, never await a possibly hanging cancel(). Explicitly test late completion after timeout and exactly-once cleanup.
4. Preserve the local report contract, avoid logging raw response bodies or credentials, and test both direct-provider error sanitization and report-level public redaction separately.

## Residual unknowns

- Parent HTTP parity report missing at inspected location; its separate branch may contain later changes.
- Native browser fetch AbortSignal behavior under arbitrary streams remains unproven by this injected-transport test.
- JS string allocation and underlying network buffering may exceed raw response bytes; no reliable maximum heap figure claimed.
- Header-only rejection, status validation, streaming body cancellation and real browser behavior need separate verification.
- No integration, merge, push, deploy, CI or hardware access was performed.
