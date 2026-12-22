# DG07 native stream byte-edge oracle D

- OCP: `DIALECTIC-GRID-DG07-BYTE-EDGE-NATIVE-STREAM-20261121-DEAE6A`
- Unique: `DG07-BYTE-EDGE-NATIVE-STREAM-20261121-D`
- Parent: `DIALECTIC-GRID-20261121-DG07-HTTP-ABORT-BYTE-EDGE-FU-C-20261121-364C32`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Node: `v26.13.1`
- Owned oracle: `docs/release-review/dg07-byte-edge-native-stream-d.test.mjs`
- SHA256 oracle: `510059e80538856206616fa11aba9d27efe975ad9f48aaacc475b295ca40a646`
- Reference C oracle: `docs/release-review/dg07-http-abort-byte-edge-fu-c.test.mjs`
- SHA256 reference: `99dab2df3abdb10e7810ce8084a15dbd9873dbda79fb418a313a92cf88e5da95`

## Reproducible verification

```sh
node --test docs/release-review/dg07-byte-edge-native-stream-d.test.mjs
# 12 tests, 12 pass, 0 fail
node --test docs/release-review/dg07-http-abort-byte-edge-fu-c.test.mjs
# 13 tests, 13 pass, 0 fail
```

## Observed versus proposed behavior

| Case | C oracle / proposed bounded reader | Native Node result |
|---|---|---|
| 4095-byte single chunk | 4095 returned; 0 cancels | 4095 returned; 0 upstream cancels |
| 4096-byte single chunk | 4096 returned; 1 cancel | 4096 returned; 1 upstream cancel |
| 4097-byte single chunk | 4096 copied; 4097 observed; 1 cancel | same |
| 8 MiB single chunk | 4096 copied; 8 MiB observed; 1 cancel | same; explicitly held source remains 8 MiB |
| Source mutated after read | copied output unchanged | copied output unchanged; source retained independently |
| 2048 + 8192 bytes | truncate output after next chunk | 10240 bytes observed, 4096 output, 1 cancel |
| BYOB byte stream | not exercised in C fake reader | native byte stream writes into a 4096-byte caller view |
| BYOB on default stream | not exercised | TypeError |
| Tee with open source | not exercised | 1 upstream cancel only once both branches canceled |
| Tee second branch | not exercised | second reader receives full 8 MiB after first copies 4096 |
| Response.clone | not exercised | clone consumes 8 MiB even after original caps and cancels |
| Already-closed tee upstream | not exercised | upstream cancel may remain 0 after branch cancellation |

### Interpretation and limitations

`Uint8Array.from(chunk.subarray(0, n))` creates an independent compact copy. It does **not** prove a maximum process allocation, maximum resident set, or prompt release of an original source chunk. The native 8-MiB source allocation is directly evidenced by its `byteLength` while a fixture retains a reference; garbage collection or RSS reclamation was not inferred. Tee and clone can make an entire chunk reachable through another consumer. The first test run (10/12) exposed prefetched source closure before both tee cancellations; the corrected deterministic open-source fixture passed 12/12. This is a semantic distinction, not a production change.

Sources examined: native Node `ReadableStream`, `Response`, `ReadableStream.getReader({mode:'byob'})`, `ReadableStream.tee()`, `Response.clone()` exercised directly by this test, existing bounded oracle `dg07-http-abort-byte-edge-fu-c.test.mjs`, and production `web/analysis.mjs` imported by that reference oracle. No remote network, provider, production edit, merge, push or deployment.

## Three distinct operator follow-ups (ready-to-dispatch briefs)

The strict two-file ownership boundary prevents writing three additional prompt files here; these are preserved as fully scoped candidate prompts. **No dispatch has been verified.** Every dispatched child must receive the full recursive delegation contract from the parent task unchanged.

### FU1 — Closed-vs-open tee cancellation

**OCP identity:** `DG07-NATIVE-STREAM-TEE-CLOSE-STATE-FU1-20261121`.

**Prompt:** In dialectic-grid at pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a, independently verify native ReadableStream tee cancel accounting for three source states: open, close already requested, and error. Own only `docs/release-review/dg07-native-stream-tee-close-fu1.test.mjs` and paired report; no source edits or network. Add at least six deterministic node tests testing source cancel count and cancel reasons, specifically distinguishing zero cancel after terminal close from exactly one source cancel when both branches abandon open source. Run node --test, record Node version, SHA256, source references and OCP checkpoint. Coordinate file claims. Do not duplicate the D oracle.

**Acceptance:** 6+ passing tests, explicit state/cancel matrix, test command and hashes.

### FU2 — BYOB allocator / detach behavior

**OCP identity:** `DG07-NATIVE-STREAM-BYOB-DETACH-FU2-20261121`.

**Prompt:** In dialectic-grid at pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a, independently test Node native byte-stream BYOB 4096-byte views against 8-MiB producer allocation, reused views, partial reads, close and cancellation, and transferred/detached ArrayBuffer semantics. Own only `docs/release-review/dg07-native-stream-byob-fu2.test.mjs` and paired report; no production changes or network. Use 6+ deterministic node tests, identify precisely which allocations are retained or merely observed, compare against D oracle, capture Node version, SHA256 and final OCP checkpoint. Propagate recursive delegation contract unchanged to any child.

**Acceptance:** 6+ tests, source-vs-destination allocation matrix, no unsupported RSS claims.

### FU3 — Clone eager buffering and cancellation

**OCP identity:** `DG07-NATIVE-STREAM-CLONE-QUEUE-FU3-20261121`.

**Prompt:** In dialectic-grid at pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a, measure native Response.clone/tee queue behavior when one branch stalls, the other copies at most 4096 bytes, and source yields multiple 8-MiB chunks. Own only `docs/release-review/dg07-native-stream-clone-queue-fu3.test.mjs` and paired report; offline, no production edits. Use deterministic counters for pull/enqueue, bytes reachable by each branch, cancel calls, and eventual cleanup; at least 6 tests, explicit no-RSS-upper-bound limitation, Node version, hashes and final checkpoint. Coordinate with existing native-clone-tee owner to avoid overlap. Propagate recursive delegation contract unchanged to any child.

**Acceptance:** 6+ passing tests, queue/cancel matrix, no unbounded/hanging test.
