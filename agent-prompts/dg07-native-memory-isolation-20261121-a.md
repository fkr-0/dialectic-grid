# DG07 native process-isolated memory peak oracle

Unique follow-up: DG07-NATIVE-MEMORY-ISOLATION-20261121-A
Parent OCP: DIALECTIC-GRID-07-RESOURCE-NATIVE-RESPONSE-FU-20261121-A-20261121-2B21F1
Project: dialectic-grid. Pinned HEAD: 25b4265de3afcd0847f22a4fe389b73e6662857a.

Read docs/release-review/07-resource-native-response-fu.md and tests/07-resource-native-response-fu.mjs before work. Host-only, no live providers, no production source or shared-file edits. Own only docs/release-review/07-native-memory-isolation-fu.md and tests/07-native-memory-isolation-fu.mjs. Run one Node child process per fixture, 1MiB/16MiB native ReadableStream Response 200 and 503. Sample process.memoryUsage and v8 heap stats at bounded intervals, report baseline, max observed RSS/external/heap, afterGC, child exit codes. No claims of exact peak/wire bytes. Compare to parent test, no production edits.

Acceptance: self-contained Node test exits 0; exact command, stdout/exit, SHA-256 of both unique artifacts; limitations and exact findings documented. Report completion via agent_checkpoint with the exact received OCP identity; do not make legacy next.md. Check catalog and sibling ownership before further dispatch.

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
