# DG07-HISTORY-ASYNC-EXPORT-SEAM-20261121-C

- Parent: DIALECTIC-GRID-ASYNC-RACE-20261121-FC391E
- Dispatched OCP: DIALECTIC-GRID-DG07-HISTORY-ASYNC-RACE-4C97C1-A-EXPORT-SEAM-20261121-630B3C
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Boundary: HOST ONLY; no source edits or browser/device/network activity.
- Parent report/test named in prompt: unavailable in checkout at investigation time.

## Reproduction

`node tests/07-fu-history-async-export-seam-c.mjs` exits 0, **10 deterministic assertions on each pin, 20/20 total**. It extracts and executes the original app function bodies, injects deferred analysis promises, and invokes the actual converter implementations extracted from Git blobs. It is a host seam test, not a complete DOM integration or browser test.

| Case | Actual (both pins) | Classification |
|---|---|---|
| 01 invalidate pending | `analysisReport=null` | observed |
| 02 stale completion | `OLD` restored | observed, violation |
| 03 JSON export | byte-for-byte equal to converter output for `OLD` | observed |
| 04 Markdown export | byte-for-byte equal to converter output for `OLD` | observed |
| 05 newer completion first | `NEW` | observed |
| 06 older completion second | `OLD-LATE` overwrites `NEW` | observed, violation |
| 07 export overwritten state | JSON `grid.title=OLD-LATE` | observed, violation |
| 08 handlers after invalidate | no downloads | observed |
| 09 programmatic quick export while pending and null | no downloads | observed |
| 10 export after late completion | Markdown contains `RESULT-LATE` | observed, violation |

## Source evidence

- `web/app.mjs:434-437`: invalidation nulls report without invalidating pending run generation.
- `web/app.mjs:439-457`: unguarded assignment after await at line 444; button disabled is not a programmatic reentrancy guard.
- `web/app.mjs:459-469`: exporters guard only report existence; no comparison with workspace revision, launch epoch or run token.
- `web/app.mjs:739-741`: event registrations.
- `web/analysis.mjs:643-649`: JSON schema check plus stringify and Markdown schema check; neither checks current workspace freshness.
- Both pins contain byte-identical `web/app.mjs` SHA256 `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`.
- Baseline `web/analysis.mjs` SHA256 `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`; candidate SHA256 `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`.

## Byte-exact exported evidence

Harness-generated fixtures are explicit and deterministic, not production data. All SHA values are computed over UTF-8 exact bytes passed to `download`, including JSON terminal LF.

| Payload | SHA256 |
|---|---|
| OLD JSON | `870ceb49a9e15421d8e48c0fd777e0221e34cfc2a885bdde6f151d92f4f0aa1d` |
| OLD Markdown | `12c50ffb270fe432d004c35353d17fdb5cba9a543097c348d64a6e874e662476` |
| OLD-LATE JSON | `8d30b1dc3facb14b9d24f69d2f49536e893e27688cce35c4e6cece864a7175af` |
| LATE Markdown | `96edd606b700a8928683072bbbefa3d07d42258034f09db155a0af2f91ff88dc` |

The executable test emits the **full exact UTF-8 payload bodies** and their SHA256 for both pins; the JSON includes `"grid": {"title": "OLD", "revision": 1, ...}` and the Markdown heading `# Argument analysis — OLD` with `- Grid revision: 1`. This is reproducible byte evidence; the hashes above are an abbreviated index, not a substitute for the emitted bytes.

## Distinctions and recommendations

**Observed**: stale callbacks repopulate the in-memory report and both export paths use it without freshness verification. **Inferred**: a real user save/import/remote edit can expose stale export when invalidation happens before an earlier analysis settles; this harness does not exercise the entire event lifecycle. **Not established**: persisted-grid corruption, browser download success, or real remote scheduling characteristics.

1. Capture a monotonically increasing analysis generation at invocation. Increment it on every invalidation and new run; commit results and status only when generation matches. Test rejected/fulfilled stale promises and `finally` button ownership.
2. Bind report to a stable grid identity/revision and independently verify both at export time; generation alone does not cover mutation without invalidation.
3. Exercise actual document event handlers, DOM disabled click behavior and programmatic `.click()` with a host DOM stub; ensure no stale URL or misleading success status.
4. Add a zero-download contract on conversion and Blob failures with separate status treatment, without conflating current in-memory sink with pre-existing external files.
+
## Canonical follow-up registration and capacity

At verification time `chatgpt-ops status` reported `operator.admission.allowed=false`, reason `no free abc window`; five fleet windows had 16/16 tabs each. No browser growth, reaping, or unsafe bypass was attempted.

Three distinct prompt files were registered via `chatgpt-ops run ... --hold` as canonical draft OCP tasks, **not delivered**:

| Ref | Identity | File |
|---|---|---|
| `e097a` | `DG07-ASYNC-EXPORT-GENERATION-ARBITRATION-20261121-630B3C-1` | `prompts/07-fu-async-export-generation-arbitration-630b3c.md` |
| `2535f` | `DG07-ASYNC-EXPORT-REVISION-IDENTITY-20261121-630B3C-2` | `prompts/07-fu-async-export-revision-identity-630b3c.md` |
| `fdf90` | `DG07-ASYNC-EXPORT-EVENT-DOWNLOAD-20261121-630B3C-3` | `prompts/07-fu-async-export-event-download-630b3c.md` |

Once the operator has confirmed free capacity, invoke `chatgpt-ops go e097a 2535f fdf90` (or separately in bounded batches) after rechecking their canonical states; do not create replacements. Dispatch receipts and worker checkpoints remain pending.
