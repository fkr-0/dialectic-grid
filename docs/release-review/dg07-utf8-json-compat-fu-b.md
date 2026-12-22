# DG07 UTF-8 FU-B-2 — JSON-only compatibility and failure boundary

Canonical follow-up: `DG07-UTF8-FU-JSON-COMPAT-BOUNDARY-20261121-B`.
OCP: `DIALECTIC-GRID-DG07-UTF8-INTEGRATION-FU-B-2-20261121-20261121-7C2E4F`.
Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`.

Read-first parent: `dg07-utf8-fu-integration-oracle.md` and `dg07-utf8-fu-integration-oracle.test.mjs`. `web/analysis.mjs` is observational only. Test via:

    node --test docs/release-review/dg07-utf8-json-compat-fu-b.test.mjs

All fetch results are duck-typed, injected objects. No network or real provider used.

## Compatibility decision table — pinned baseline

| Scenario | Observed provider result | Engine / propagation | Future branch policy |
| --- | --- | --- | --- |
| OK JSON-only, absent body | `json()` succeeds | `hybrid-api` | Preserve legacy **unmetered** fallback |
| OK body undefined, json available | Succeeds | `hybrid-api` | Same fallback |
| OK body getter throws, json available | Getter never accessed | `hybrid-api` | Define explicit getter-error behavior |
| OK json missing | TypeError | Rejects, no local fallback | Stable capability error |
| Abort during non-cooperative json | May still resolve after timeout | `hybrid-api` despite aborted signal | Define bounded-settlement policy |
| json throws AbortError | Timeout error | Rejects | Preserve mapping |
| Malformed content/envelope/semantic array | Extraction, parse or sanitize error | Rejects | Preserve validation |
| HTTP 503 missing text | Status-only error | Rejects | Preserve status |
| No provider | No fetch | `local`, null semanticProvider | Preserve |

## Minimal transport-branch proposal (unimplemented)

1. On OK response inspect `body` defensively. When `getReader()` exists, count Uint8Array transport bytes before concatenation, enforce ceiling, fatal UTF-8 decode and parse a complete envelope. Make getter-exception handling explicit, without an implicit downgrade of security guarantees.
2. Otherwise, when `json()` is callable, preserve JSON-only compatibility and classify the path as **unmetered legacy**, never claiming a raw-byte cap.
3. If neither is usable, reject with a stable capability error. Retain independent bounded handling of non-2xx diagnostics, and continue to report HTTP status.
4. Specify timeout settlement separately from signaling: `AbortController.abort()` does not force a deliberately non-cooperative `json()` promise to settle. A deadline race would need late rejection handling.
5. Preserve `local` only without provider; provider success yields `hybrid-api`; provider failure propagates unless explicit product policy changes.

## UNKNOWN

- Native Fetch behavior on malformed wire bytes is not established by injected fake responses.
- Provider-specific AbortSignal honoring and actual over-wire byte limits are unknown.
- Policy for body getter failures and unmetered fallback requires a security/product decision.
- No stream implementation, real transport integration, live provider or end-to-end test was performed.
