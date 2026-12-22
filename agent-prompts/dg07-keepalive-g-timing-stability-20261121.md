# Test native fetch delayed listener removal stability

Unique identity: `DG07-KEEPALIVE-G-TIMING-STABILITY-20261121-C`
Parent OCP: `DIALECTIC-GRID-DG07-NATIVE-FETCH-KEEPALIVE-G-20261121-20261121-437AF0`
Project: dialectic-grid. Priority 75.

Independently investigate whether 30 ms delayed add/remove observations in docs/release-review/07-fu-native-fetch-keepalive-G.test.mjs are stable. On pinned baseline 25b4265de3afcd0847f22a4fe389b73e6662857a, own only docs/release-review/07-fu-native-fetch-timing-C.test.mjs and .md. Run repeated bounded sequential/parallel success/503/body-abort loopback cases, record immediate/microtask/setImmediate/30ms/100ms matrices and actual request socket IDs, assert outcomes only where timing nondeterministic, identify version-dependent variance. All servers always cleaned; 100% node --test pass, Node version, hashes, checkpoint. No production edits or external requests.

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
