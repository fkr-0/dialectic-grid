# DG07 HTTP non-OK accessor fault injection

- OCP: `DIALECTIC-GRID-DG07-GETTER-HTTP-ERROR-FU-20261120-65C8EE-20261120-DDD933`
- Follow-up identity: `DG07-GETTER-HTTP-ERROR-FU-20261120-65C8EE-B`
- Parent: `DIALECTIC-GRID-GETTER-SNAPSHOT-20261120-65C8EE`
- Baseline: `25b4265`; candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (detached isolated worktree).
- Scope: HOST only; no network/browser/device/CI/push/deploy/cleanup. Source unchanged.
- Source SHA-256 (`web/analysis.mjs`): `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`
- Isolated test: `tests/getter-http-error.test.mjs`, SHA-256 `4301e492e5de9ce36d6e59c6f39096d7e9871fa76d37c453e62eaae639a67e8a`.
- Command: `node --test tests/getter-http-error.test.mjs` → 9 passed, 0 failed, Node test runner; initial invalid fake HTTP endpoint was corrected to HTTPS (still fake fetch, no network).

## Exact code seam

`web/analysis.mjs:629` tests `!response?.ok`. Lines 630–635 initialize detail, evaluate `await response.text()` exactly once within a broad catch, convert the result using `excerpt(...,240)`, and swallow any getter/call/await/coercion exception by resetting detail to empty. Line 636 throws `Error("AI endpoint failed with HTTP " + response?.status + (detail ? ": " + detail : ""))`. The outer catch at 643–646 reclassifies only errors with `name === "AbortError"`. The success-specific two-step `typeof response.text === "function" ? await response.text() : ...` occurs at line 639 and is **not** executed after the HTTP throw. It has distinct accessor semantics and belongs to the sibling getter/success investigations.

## Verified matrix

| Fake-fetch case | text getter reads | text method calls | Provider error (exact) |
|---|---:|---:|---|
| ordinary text | 1 | 1 | `AI endpoint failed with HTTP 503: temporary down` |
| throwing getter | 1 | 0 | `AI endpoint failed with HTTP 503` |
| noncallable text property | 1 | 0 | `AI endpoint failed with HTTP 503` |
| getter first function, second undefined | 1 | 1 | `AI endpoint failed with HTTP 503: first` |
| rejecting text method | 1 | 1 | `AI endpoint failed with HTTP 503` |
| absent status | 1 | 1 | `AI endpoint failed with HTTP undefined: gone` |
| receiver-sensitive text method | 1 | 1 | `AI endpoint failed with HTTP 503: bound` |
| second-read sentinel throws on read 2 | 1 | 1 | `AI endpoint failed with HTTP 503: first only` |
| null response | 0 | 0 | `AI endpoint failed with HTTP undefined` |

The getter/function cases show exactly one property read. The receiver-sensitive method sees `this === response`; no detached method invocation occurs. Exceptions on non-OK response body retrieval are intentionally/non-discriminately erased, but the status-bearing provider error survives. An absent status is interpolated as `undefined`, which is misleading but faithful to the current fake-transport contract. No claim is made about actual HTTP Response status invariants.

## Structured follow-ups and dispatch boundary

Existing OCP siblings observed before dispatch:
- `DIALECTIC-GRID-DG07-GETTER-RECEIVER-IDENTITY-FU-20261120-65C8EE-20261120-EBB120` (queued): receiver identity.
- `DIALECTIC-GRID-DG07-GETTER-REPORT-FALLBACK-FU-20261120-65C8EE-20261120-8521CB` (queued): success/report fallback.

Three distinct further briefs follow. **Not dispatched**: `chatgpt-ops status` returned `admission.allowed=false`, reason `resource health policy blocks admission`, memory 82.71% against ceiling 66%, five windows × 16 occupied tabs. No bypass/cleanup. Because ownable paths are strictly this report and isolated tests, these prompts are retained here rather than writing unauthorized prompt-queue files. They can be materialized as separate prompt files and submitted by the operator once capacity and path ownership permit.

### Follow-up 1: DG07-HTTP-STATUS-ACCESSOR-FU-20261120-DDD933-A

Owner: non-OK status property faults only. HOST ONLY. Candidate 7f07e44, baseline 25b4265; immutable source, isolated fake-fetch tests. Independently test response.status getter throwing, status Proxy trap, undefined/null/NaN/BigInt status, status with throwing toString and status read count. Separate HTTP branch failure from outer AbortError remapping. Deliver a self-contained evidence report with exact error type/message, getter and call counters, SHA-256, and minimal reproducible Node command. Never modify main/source, use network, browser, deploy or push. Check existing OCP children first. Follow-up if genuine uncovered issue.

### Follow-up 2: DG07-HTTP-BODY-EXCERPT-FU-20261120-DDD933-B

Owner: non-OK body/excerpt details only. HOST ONLY. Candidate 7f07e44, source read-only, isolated tests. Test empty string, 240/241 character bounds, strings with control characters and Unicode surrogate pairs, text() returning undefined/null/object with throwing Symbol.toPrimitive, a Promise that resolves after delay, and a never-settling promise with AbortController timeout. Record actual excerpt output, counts, terminal error, and whether timeout genuinely bounds awaited body. Do not duplicate status-accessor or success-path tests. Deliver report/test file/hashes and structured followups.

### Follow-up 3: DG07-HTTP-OK-ACCESSOR-BOUNDARY-FU-20261120-DDD933-C

Owner: branch selection and side-effect ordering only. HOST ONLY. Candidate 7f07e44, source immutable, fake-fetch. Test ok getter throwing, first/second ok reads with distinct values, ok truthy nonboolean values, nullish response, and explicit fake 200 with ok=false; assert whether body is called, provider error, status access count, and that no successful JSON processing takes place on !ok. Avoid sibling receiver-identity and report-fallback work. Deliver independent Node tests, exact source lines/hashes and concise remediation recommendation if a genuine defect appears.

## Mandatory recursive delegation contract for each follow-up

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
