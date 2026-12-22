# DG07 stream-byte / UTF-8 adversarial oracle

- Canonical OCP: `DIALECTIC-GRID-20261121-DG07-STREAM-UTF8-ORACLE-09ECB3-20261121-79CF17`
- Parent: `DIALECTIC-GRID-20261120-DG07-JSON-STREAM-SEAM-20261120-09ECB3`
- Pinned application HEAD: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (detached isolated worktree).
- Sibling prototype fixture resides in a **separate** worker worktree and is absent from the pinned Git tree. SHA-256: `626792d7697e93615e48fe8b8b885a489253f0031a39f1bda1aa7efe6e7d34a3`.
- Sibling explanatory report SHA-256: `c75670b758efc0b9c10ead1f6dd4b835753e09e3dd24084dd369037d56ebfda2`.
- Independent local oracle: `docs/release-review/07-fu-stream-utf8-oracle.test.mjs` SHA-256 `359a6af18b9cd7307de78dfd5fb9ab92515c6b2df9653910462c2303144d4717`.
- Exact repro: `node --test docs/release-review/07-fu-stream-utf8-oracle.test.mjs` — 10/10 pass, Node test runner, 2026-11-21. Tests reproduce defects by asserting the undesirable prototype behavior, **not** by claiming the defects are fixed.
- Host-only. No source, original checkout, camera, network, CI, deploy, tag or push changes.

## Independent falsification matrix

| Probe | Observed result | Assessment |
| --- | --- | --- |
| 0, 1, 262144 received bytes | Pass; output lengths match; no cancellation | Inclusive budget is correct |
| 262145 bytes in 262144+1 chunks | Rejects `too large`, two reads, one cancellation | Correct byte threshold |
| Every 1- and 2-cut split of `A😀é中Z`, including empty fragments | Every split decodes identically | Concatenate-before-fatal-decode works |
| Overlong 2/3/4-byte, surrogate, out-of-range and truncated UTF-8 | All throw `TypeError` | Fatal UTF-8 semantics correct |
| String, Array, DataView, null, ArrayBuffer chunks | Rejects, **zero cancellations** | Resource cleanup gap |
| `read()` throws | Rejects, **zero cancellations** | Resource cleanup gap |
| One 524291-byte chunk | One read, one cancel, rejects | Bounded storage despite oversized value; transport already allocated huge chunk |
| 100 zero-length chunks | Completes | Correct finite handling |
| Unbounded asynchronous zero-length chunks | Requires AbortSignal; otherwise can spin indefinitely | Deadline must be unconditional, not solely caller-supplied |
| `cancel()` never resolves after byte overflow | **Promise remains pending** beyond 35ms | Critical: `finally await cancel()` defeats bounded settlement |
| Abort while `read()` hangs and `cancel()` never resolves | **Promise remains pending** beyond 35ms; cancellation invoked twice | Critical: abort race is insufficient |
| AbortSignal with 13 empty chunks and end | 15 listeners added, only 1 explicitly removed | Per-read abort-listener retention; after successful completion abort callbacks may still fire (once-listeners only clear on abort) |

### Additional distinctions

- The oracle deliberately copies the sibling `boundedReader` algorithm into a separate test, as the sibling does not export it. Its correctness is tied to the pinned prototype fixture hash above; this is **model-level** verification, not a live integration test. Exact raw-body semantics can be proved only once the production helper is implemented.
- Bytes are counted via `Uint8Array.byteLength`, not string length, and the limit is inclusive. A huge chunk is rejected after the transport has created it; the reader cannot prevent an upstream source from allocating a huge chunk.
- The current production `response.text()` path, including non-OK responses, remains unmetered, as established by the sibling report. No production repair was performed.
- The zero-length asynchronous stream test is terminated by abort to prevent an unbounded test process. It is not a direct non-abort hang test (the never-resolving read separately proves absence of a deadline).

## Narrow production repair

1. One shared operation deadline across fetch, each read and error-body handling; reject even if transport ignores abort/cancel. Guarantee completion on timer, rather than awaiting `cancel()` or `reader.releaseLock()` as part of the critical path.
2. Use a per-read abort race with **symmetric cleanup** of abort handlers on every read settlement. Distinguish internal timeout from external cancellation. Avoid unhandled late rejections.
3. On *every* abnormal exit (invalid chunk, read failure, malformed UTF-8, budget excess, external abort), request cancellation at most once, catch its rejection asynchronously and never await indefinite cancellation. Release lock when legally possible; record if blocked by unsettled pending read.
4. Count actual incoming bytes by checking `chunk.byteLength > limit - total` before append; accept exactly `limit`; reject non-Uint8Array; accumulate no more than `limit` bytes. Do not trust `Content-Length` or `response.json()` reserialization as a raw-byte oracle.
5. Decode once with fatal UTF-8; use the existing parser and semantic content cap independently. Apply the same boundary to non-2xx error bodies and preserve sanitized local fallback.
6. Test malicious implementations of the reader protocol: synchronous throws from `getReader/read/cancel`, rejection after abort, double cancellation, zero-progress reads, and huge chunks. Maintain an explicit cap/timeout policy for pathological streams.

## Canonical ChatGPT ABC dispatch receipts

- FU-1: `chatgpt-ops run` returned `sent 8f98a ... -> running` (2026-11-21).
- FU-2: `chatgpt-ops run` returned `sent db79b ... -> running`.
- FU-3: `chatgpt-ops run` returned `sent e5dee ... -> running`.
- Each submission was extracted read-only from its uniquely delimited brief below, with the complete mandatory recursive contract appended; no legacy queue file or manual browser action was used. These receipts establish dispatch status, **not worker completion**. Follow-up artifact verification remains pending.

## Three disjoint ABC follow-up briefs

These are independent *operator dispatch* tasks, not permission for this worker to change shared source. Every child must retain this task's host-only, no-network, no-source-change, no-deploy boundary until separately authorized.

### FU-1 — Cancellation settlement and listener lifecycle

Unique identity: `DG07-UTF8-ORACLE-FU-CANCEL-20261121-A`.
Read pinned app code, this oracle, sibling fixture. Own a unique document and Node test ending `-cancel-lifecycle`. Prove bounded settlement when `read()` hangs, `cancel()` hangs/rejects/throws, abort precedes reader creation, and late read settlement races abort. Assert exactly-once cancellation and add/remove listener balance. Do not modify shared source. Deliver test transcript, file hashes and actionable bounded repair design.

### FU-2 — Raw-byte integration versus provider fallback

Unique identity: `DG07-UTF8-ORACLE-FU-INTEGRATION-20261121-B`.
Own unique `-integration-oracle` docs and Node test. On pinned HEAD, inject stream-only fake responses and confirm baseline lack of byte metering for valid envelopes, high astral Unicode, invalid transport chunks, non-OK HTTP and JSON-only compatibility. Distinguish test harness behavior from real wire promises, ensure never use live provider. Deliver exact reproduction, engine fallback state and a minimal integration design; no implementation edits.

### FU-3 — Pathological iterator and resource cap

Unique identity: `DG07-UTF8-ORACLE-FU-RESOURCE-20261121-C`.
Own unique `-resource-oracle` docs and Node test. Falsify streams with zero-byte loops, very large single chunks, `byteLength` boundaries, detached or cross-realm buffers, stream getter exceptions, invalid done/value combinations, delayed rejects and `Content-Length` mismatch. Quantify read/cancel calls and memory retained, test actual inclusive bytes; no source edits. Deliver evidence/hashes/repair constraints.

### Recursive delegation contract (must be copied verbatim in each dispatched child)

MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
/home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
/home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
legacy queue files. When you identify a substantial independent operation field that
cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
child to propagate it unchanged to its children. Retain integration responsibility:
worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
and record durable checkpoints. No child may exceed the hardware safety boundaries
above. Use operator skill yourself even if workers are not needed, for task/checkpoint
evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
