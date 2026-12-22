# DG07 UTF-8 FU-B — raw-byte integration oracle

Identity: `DG07-UTF8-ORACLE-FU-INTEGRATION-20261121-B`.
Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
Scope: `web/analysis.mjs` observational only; no source edits, live provider, network, hardware or deployment.

## Reproduce

```sh
node --test docs/release-review/dg07-utf8-fu-integration-oracle.test.mjs
```

The harness injects `fetchImpl` into `createOpenAICompatibleProvider`. Endpoint `https://invalid.example/v1` is a sentinel; no network fetch is performed. This observes the baseline directly, not an imagined stream adapter.

## Findings

- Success path at `web/analysis.mjs:627` calls `response.json()` without reading `response.body`, counting raw bytes, or verifying strict UTF-8. A stream-only fake with a deliberately throwing `json()` rejects even when its bytes are a valid JSON envelope. A body-only fake lacking `json()` also rejects.
- An injected shim that implements `json()` can return valid parsed data despite a separately supplied body containing malformed UTF-8 bytes. That is a **fake contract mismatch**, not proof that native Fetch's `Response.json()` accepts invalid UTF-8 or that actual wire bytes can disagree with decoded JSON.
- Astral `🧪` (UTF-8 four bytes versus two JS UTF-16 code units) demonstrates byte-count versus string-length divergence. The baseline accepts the supplied large parsed object and subsequently truncates semantic summary to 4,000 characters; that is not a response-body byte ceiling.
- HTTP 503 uses `response.text()` and `excerpt(..., 240)` of decoded text; stream-only fake with a throwing `text()` produces only the status. Neither approach proves byte-bounded error reading.
- A JSON-only fake succeeds, preserving the existing compatibility interface. `analyzeGrid` without a provider reports engine `local`, with a successful provider reports `hybrid-api`; with a failing provider it **rejects**, rather than returning a local fallback report. Its locally constructed intermediate report is not returned. `semanticProvider` is `null` locally.
- A newly constructed `ReadableStream` may call `pull()` once due to its own queuing strategy **without any consumer reader**. The test deliberately does not equate `pull === 0` with zero application consumption; direct code inspection establishes that no `getReader()` occurs.

## Minimal integration design (unimplemented)

1. Put a bounded `Uint8Array` reader inside `createOpenAICompatibleProvider`, only when a real `response.body.getReader` exists; track actual `chunk.byteLength` with a strict maximum and abort/cancel semantics, not text/codepoint/UTF-16 length. Check chunks' types and cap before combining them; bound cumulative memory.
2. Decode the completed bounded bytes using `new TextDecoder("utf-8", { fatal: true })`; reject malformed UTF-8 including boundary-split sequences; parse the complete JSON envelope, retaining existing content extraction/sanitization.
3. Bound non-2xx bodies separately before rendering a sanitized error excerpt (HTTP status always retained); don't read unbounded text first. Define deterministic behavior for unreadable, aborted, malformed or over-budget bodies.
4. Preserve JSON-only `response.json()` compatibility as an explicitly **unmetered legacy fallback**, or reject it with a separately versioned contract; never claim a byte-bound security guarantee on that path. Record which transport branch ran in test evidence.
5. Preserve existing engine modes and explicit failure propagation unless product policy deliberately adds an opt-in fallback. Add native `Response` tests (real body bytes) as distinct tests from adversarial duck-typed `fetchImpl` fakes.

## Exclusions and uncertainties

These tests are not an E2E wire proof: Fetch implementations may buffer/decode internally, fake `json()` can lie about its body, and stream scheduling can prefetch. No upstream API or provider was contacted. All changes are isolated to this document and its dedicated Node test.
