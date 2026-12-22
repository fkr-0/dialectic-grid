# Independently verify Node native ReadableStream memory and cancel accounting

- Unique OCP identity: DG07-BYTE-EDGE-NATIVE-STREAM-20261121-D
- Parent: DIALECTIC-GRID-20261121-DG07-HTTP-ABORT-BYTE-EDGE-FU-C-20261121-364C32
- Project: dialectic-grid; pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a.

Own only docs/release-review/dg07-byte-edge-native-stream-d.test.mjs and .md. Use actual Node ReadableStream/Response, separately measure 4096-byte copied output vs outstanding source allocations for 8-MiB first chunk, BYOB where supported, tee/clone buffering and cancel count; >=8 deterministic node tests. No production changes or network. Compare with existing C oracle and report evidence, test command, SHA256.

Acceptance: run node --test on the owned test file, attach observed/proposed matrix, source references, sha256, and final agent_checkpoint with this exact task identity. Independently verify against docs/release-review/dg07-http-abort-byte-edge-fu-c.test.mjs. Do not merge, push, deploy, access live provider or edit shared source. Use normal projmgrauth workspace tools.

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

