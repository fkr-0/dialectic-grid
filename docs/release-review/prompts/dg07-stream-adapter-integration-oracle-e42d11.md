# Verify stream-only and JSON-only adapter boundary

## Identity
Unique follow-up OCP: `DIALECTIC-GRID-DG07-ADAPTER-INTEGRATION-FU-E42D11-C`
Parent: `DIALECTIC-GRID-20261121-DG07-STREAM-HTTP-PARITY-09ECB3-20261121-E42D11`
Project: dialectic-grid.

## Goal and ownership
Own only docs/release-review/07-fu-adapter-integration-e42d11.md and unique .test.mjs. Inspect pinned 7f07e440, HTTP parity report and earlier seam at git 01eca80; build offline end-to-end analysisGrid oracles for 200 valid/malformed/invalid UTF-8 stream-only responses, json()-only explicit fixture adapter, Content-Length and local fallback. Specify narrow implementation seam without changing web/analysis.mjs.
Claim exact paths before writing, preserve dirty peers. Use authenticated projmgrauth Workspace Bridge in an isolated worktree pinned at `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`. Read `docs/release-review/07-fu-stream-http-parity.md` from the parent worktree when available; if absent, use the task's source evidence and identify the gap. Do not create next.md.

## Acceptance
- `node --test docs/release-review/07-fu-adapter-integration-e42d11.test.mjs` passes with scenario-by-scenario assertions.
- Report SHA-256 for report/test, source lines and test counts, sanitized errors/local fallback, residual unknowns.
- Write a durable checkpoint with exact dispatched OCP task ID and bounded follow-ups.

## Safety
Host-only; no network, CI, deploy, push/tag, hardware, live provider, shared implementation or original repository edits. No merges. Leave isolated additions uncommitted for review.

## MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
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
