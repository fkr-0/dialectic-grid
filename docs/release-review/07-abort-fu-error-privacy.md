# DG07 abort follow-up: HTTP error privacy and timeout precedence

- OCP: `DIALECTIC-GRID-DG07-ABORT-FU-ERROR-PRIVACY-20261120-B-20261120-4F7173`
- Parent: `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-TIMEOUT-CANCEL-20261120-8C80EE`
- Scope: host-only; pinned baseline `25b4265`, candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`; no source changes
- Parent evidence requested: `docs/release-review/07-fu-wire-http-error-abort.md` **absent at pinned candidate**; no parent claims adopted without verification.

## Reproduction

From candidate worktree root:

```sh
node docs/release-review/07-abort-fu-error-privacy.test.mjs
```

Uses only Node built-ins, injected fake `fetchImpl`, and a synthetic canary; no network. Each hanging case is bounded by a test-side 160 ms Promise.race; the **provider invocation itself remains unresolved**. All assertions passed on the pinned candidate (Node exit 0).

## Behavioral matrix (observed)

| Input / transport behavior | Direct `provider.analyze` | `analyzeGrid` | Implication |
| --- | --- | --- | --- |
| HTTP 401, 403, 429, 500; `text()` returns sensitive canary | Rejects `HTTP <status>: SENSITIVE_CANARY...` | Local fallback, generic error; no canary | **Direct caller leak** |
| Same statuses; `text()` rejects with sensitive error | Rejects `HTTP <status>`; no body/canary | Local fallback, generic | Body read exception suppressed |
| Same statuses; `text()` never settles and ignores abort | Pending past observation deadline | Pending past observation deadline | **No enforceable timeout**, no local fallback |
| Fetch ignores AbortSignal forever | Pending past observation deadline | Pending past observation deadline | Timeout is advisory only |
| Fetch rejects `AbortError` on signal abort | Rejects `AI endpoint timed out` | Local fallback, **generic connection failure**, not timeout | Timeout information lost by Error rewrap |
| HTTP 500 settles 70ms after 25ms deadline, ignores abort | Rejects HTTP 500 with sensitive canary | Local fallback generic | **Late error beats expired deadline** |
| HTTP 429 `text()` rejects `AbortError` at deadline | Rejects HTTP 429, not timeout | Local fallback generic | Inner catch suppresses abort reason and HTTP status takes precedence |

The test also checks an unchanged local report after fallback. Durations are diagnostic only, not real-time guarantees; fake transport behavior deliberately varies in AbortSignal compliance.

## Source-grounded causal chain

1. `web/analysis.mjs:607-608` starts an AbortController timer without an independent deadline Promise.
2. `615` passes `signal` to the injected fetch. Neither `await fetchImpl()` nor `await response.text()` has an explicit settling deadline.
3. `632` reads the entire error body before `excerpt(..., 240)`; `635` embeds the excerpt in a thrown Error. This risks sensitive output in direct error surfaces and unbounded body consumption.
4. The nested `catch` at `633-634` suppresses any body-read error, including `AbortError`; `645-646` converts outer AbortError into a new Error whose name is `Error`.
5. `analyzeGrid` at `528-534` deliberately hides arbitrary provider messages, but determines timeout using `error.name === "AbortError"`, which the provider has already rewritten. Consequently timeouts are classified generically.

## Recommendation (bounded, no implementation in this task)

**Release gate for direct provider API: fail** until error details are sanitized. Do not include response bodies in thrown errors; retain numeric status only (possibly a fixed status category). Cap error stream reading or skip it entirely. Preserve an explicit timeout code/name through the provider and report layer; define deadline precedence so a timeout that fires before delayed fetch/body settlement wins deterministically. Use a genuine deadline race (with safe rejection handling) for non-cooperative injected/custom transports, while aborting the underlying request. Treat `response.text()` body-read and successful JSON paths consistently. Verify no token, prompt, endpoint credential or response text reaches exported reports, diagnostics, browser UI or logs.

**Evidence limitation:** these are deterministic fake-fetch tests, not browser/network validation or proof against all asynchronous resource leaks. Source and baseline were not mutated. Follow-ups should independently examine response-body stream cancellation, timeout race settlement and UI/report logging seams.
