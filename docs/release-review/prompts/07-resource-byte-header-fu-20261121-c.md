# DG07-RESOURCE-BYTE-HEADER-FU-20261121-C

Parent OCP: DIALECTIC-GRID-11-20261121-C92281. Project dialectic-grid. Pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a. Host only; do not modify production source, share files, or contact live providers. Inspect docs/release-review/07-utf8-resource-oracle.md and run tests/07-utf8-resource-oracle.mjs first.

## UTF-8 byte and Content-Length boundary oracle

Own docs/release-review/07-resource-byte-header-fu.md and tests/07-resource-byte-header-fu.mjs. Probe explicit 262143/262144/262145 UTF-8 decoded byte counts using 4-byte astral scalar, split chunks, replacement characters, wrong header lengths, detached and cross-realm typed-array views. Compare actual Node Response.json provider acceptance to a strict local reference meter; assert equality permits only after EOF. Report exact byte counts, body consumption, hashes and caveats; no live HTTP or provider source edits.

Acceptance: self-contained Node test passes, documented exact command and observed stdout/exit, SHA-256 of new artifacts, explicit limitations and repair constraints, worker checkpoint using exact received OCP identity, no legacy next.md. Verify distinct scope and avoid duplicate catalog tasks before any recursive dispatch.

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
