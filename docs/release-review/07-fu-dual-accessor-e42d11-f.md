# DG07 adapter dual-accessor fixture precedence (E42D11-F)

- OCP: `DIALECTIC-GRID-20261121-DG07-ADAPTER-DUAL-ACCESSOR-E42D11-F-20261121-44A6E6`
- Baseline: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (detached isolated worktree)
- Scope: host-only injected `fetchImpl`; no provider traffic or implementation edits.
- Reproduce: `node --test tests/07-fu-dual-accessor-e42d11-f.test.mjs`.

## Source-specific behavior

At `web/analysis.mjs:639`, a successful response with callable `text()` selects that accessor and never calls `json()`. Thus invalid JSON, malformed inner assistant JSON, and oversize `text()` all fail closed into `analyzeGrid` local mode (`web/analysis.mjs:525-536`), even if an injected `json()` would succeed. If `text()` is absent, `json()` supplies the outer envelope, and nested content arrays with `text` fields are accepted (`web/analysis.mjs:574-582`). A `null` JSON envelope fails locally. Non-OK responses attempt `text()` for diagnostics (`web/analysis.mjs:629-636`), never `json()`. The caller's public fallback omits diagnostic details.

`Content-Length` is not inspected in the pinned adapter; both falsely short and zero headers are advisory-only fixture observations. The 256-KiB bound is measured in JavaScript string code units (`raw.length`), not UTF-8 transport bytes, and `JSON.stringify(json())` can allocate before that check. This oracle does not prove bounded network memory or actual byte metering.

## Compatibility recommendation

Preserve deterministic single-accessor selection (`text()` first on successful native Responses; `json()` only when text is absent) unless a separately versioned compatibility contract explicitly changes it. Avoid silent fallback to `json()` on malformed `text()`, which can mask discrepant transport views. If introducing byte-level limits, stream bounded bytes independently of Content-Length and retain a documented JSON-only injected-adapter path. Keep the sanitized local report fallback.

## Evidence and limitations

The test asserts exactly one fetch and at most one call per accessor; each case additionally asserts the expected accessor count, mode, sanitized fallback and unchanged local cells. These are injected synthetic response objects, not browser-native Response, byte streams, live providers or actual HTTP wire measurements. Parent `07-fu-adapter-integration-e42d11.md` and `.test.mjs` were unavailable in the pinned worktree at inspection; no parent conclusions are assumed.

SHA-256 values are reported in the OCP checkpoint after testing.
