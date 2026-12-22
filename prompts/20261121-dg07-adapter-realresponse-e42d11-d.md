# Independent real Response UTF-8 boundary

## Identity
Unique child identity: DG07-ADAPTER-FU-DG07_ADAPTER_REALRESPONSE_E42D11_D-20261121. Parent OCP: DIALECTIC-GRID-DG07-STREAM-ADAPTER-INTEGRATION-ORACLE-E42D11-20261121-455BFE.

## Goal and ownership
Own docs/release-review/07-fu-real-response-boundary-e42d11-d.md and matching .test.mjs only. At pinned 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5, construct offline native Response fixtures (not live fetch) with split multibyte characters, astral codepoints, malformed byte sequences and byte-vs-UTF-16 thresholds. Invoke actual analyzeGrid provider through injected fetchImpl. Explicitly compare true Response text()/body behavior with synthetic stream-only oracle and avoid claiming raw-byte bounds. Assert test counts and sha256.

## Constraints
Use authenticated projmgrauth bridge and isolated worktree pinned to stated SHA. Claim only owned two artifacts. Inspect parent oracle docs/release-review/07-fu-adapter-integration-e42d11.md and its .test.mjs when available. Host-only: no network, CI, deploy, push, tag, hardware, live provider, shared implementation, original checkout edits or merge. Leave isolated additions uncommitted for review. Run node --test on unique test; report SHA-256, source lines, residual unknowns. Durable agent_checkpoint with exact dispatched OCP task ID and bounded followups; no next.md.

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
