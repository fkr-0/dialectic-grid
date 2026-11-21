# DG07 JSON-only injected transport and assistant-shape contract

- OCP: `DIALECTIC-GRID-20261120-DG07-JSON-ADAPTER-CONTRACT-20261120-EE4BA4`
- Review identity: `DIALECTIC-GRID-07-JSON-ADAPTER-CONTRACT-20261120-B`
- Source pinned: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (baseline `25b4265`)
- Scope: independent host-only test adapter review; source remains read-only.
- Reproduce: `node --test tests/web_json_adapter_contract.mjs` — **8 tests / 8 passed**.

## Source contract

`web/analysis.mjs:638-641` prefers `response.text()`. When absent, `JSON.stringify(await response.json())` synthesizes *new* JSON text, checks its UTF-16 string length against `256 * 1024`, then parses it. `extractAssistantContent` at lines 574-581 accepts only `choices[0].message.content` as a string or an array whose members supply string `text` fields; the parts are concatenated without delimiters. The inner content must parse as the strict advisory object required by `sanitizeProviderResult` at lines 467-484. Any provider exception leaves local cell analysis intact through `analyzeGrid`.

## Reproduced cases

| Fixture | Observed | Genuine HTTP JSON distinction |
| --- | --- | --- |
| Top-level `[]`, `null`, booleans, numbers, strings | Local fallback | Real JSON can encode all; none supplies a valid assistant envelope |
| `message.content` string | Hybrid | Matches equivalent HTTP JSON |
| `content: [{text: ...}]`, fragmented text parts | Hybrid | Matches equivalent HTTP JSON; joining has no separator |
| Nested `content: {text: ...}`, non-text parts, null | Local fallback | Shapes are serializable but unsupported by current extractor |
| `undefined`, cyclic object, BigInt | Local fallback | Not possible as a complete ordinary HTTP JSON value; fake-only cases |
| Function/Symbol properties | Silently omitted; fake may succeed | Such values cannot arrive as JSON properties on the wire |
| Object `toJSON()` returning valid envelope | Hybrid; hook runs exactly once | JSON parser does not execute `toJSON`; a fake can substitute arbitrary contents |
| Throwing `toJSON` or rejecting/throwing thenable | Local fallback, no secret error exposed | Arbitrary JS hooks and thenables cannot arise from native JSON.parse |
| Thenable resolving to a valid envelope | Hybrid | Promise assimilation occurs before reserialization; fake-only |
| Both `text()` (invalid) and `json()` (valid) | Local fallback; json never called | Real Response offers both, and raw text is authoritative |
| Oversized fake object with shrinking `toJSON` | Hybrid | Re-serialized output size differs from the pre-hook in-memory fake |
| Oversized raw response text | Local fallback | Length check applies to raw text, but counts UTF-16 code units rather than bytes |

## Assessment

**No production transport exploit demonstrated.** The successful fake-only `toJSON`/thenable cases prove that a test adapter can misrepresent HTTP semantics, not that remote HTTP providers can deliver executable JS values. The normal `fetch Response` exposes `text()`, so production takes the raw-body branch. The declared `MAX_PROVIDER_RESPONSE_BYTES` is not a byte-accurate limit; Unicode code units vs UTF-8 bytes and whole-body transport buffering merit independent review.

**Compatibility policy (minimal):**

1. Prefer raw `text()` as the single authoritative response substrate.
2. Restrict `json()`-only support to **explicitly marked test adapters**, not general production-like transports. For new tests use `text: async () => JSON.stringify(serializableFixture)` to model the actual wire.
3. For a retained `json()`-only adapter, document that `JSON.stringify` creates a *second* serialization boundary and reject non-JSON-representable fixtures (no custom `toJSON`, thenables, cycles, BigInt, functions, Symbols), ideally by static fixture construction and a named validator. Do not pretend runtime validation can safely inspect arbitrary hostile objects without invoking getters or proxy traps.
4. Independently enforce bounded **UTF-8 byte** accounting at the raw wire stream and separately bound nested advisory content. Fail closed, preserve local analysis and keep provider error redaction.
5. Explicitly test intended handling for modern content-parts variants (e.g. `{type:"text",text:"..."}`), non-text parts, and nested objects; accept a new shape only under a versioned documented contract.

## Overlap and limits

- `docs/release-review/07-fu-wire-json-fallback.md` and `07-followup-stream-budget.md` were checked at the original repository path on 2026-11-20; neither existed there. Their current independent worktree artifacts were not modified. This report confines itself to fake-adapter behavior and points byte/stream budgeting to the stream-budget owner.
- No live endpoint, CI, deployment, network Git, or source modification was attempted.
- Pending independent verification: UTF-8 wire-size measurement; non-JSON fixtures with accessors/proxies; a transport seam test using actual native `Response`.
