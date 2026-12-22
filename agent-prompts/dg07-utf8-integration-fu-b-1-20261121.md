# Independent native Response byte oracle

Canonical follow-up: `DG07-UTF8-FU-NATIVE-FETCH-BYTES-20261121-A`. Parent OCP: `DIALECTIC-GRID-11-20261121-D75CF5`. Repository: dialectic-grid; pinned HEAD `25b4265de3afcd0847f22a4fe389b73e6662857a`.
Read `docs/release-review/dg07-utf8-fu-integration-oracle.md` and its `.test.mjs` fixture first. Own only docs/release-review/dg07-utf8-native-fetch-bytes-fu-a.test.mjs and .md. Use real WHATWG Response backed by synthetic Uint8Array streams and actual Response.json()/text() to distinguish invalid UTF-8 replacement, a split multi-byte sequence, BOM and malformed JSON from hand-written fake json() responses. Count bytes and document exact observed runtime behavior. No source edits.

Acceptance: Node test demonstrates >=4 deterministic raw-byte cases and one oversize astral example; document the difference between parsing behavior and hypothetical byte security guarantees.
Run node --test on own fixture; provide paths, hashes, test output, precise UNKNOWNs and canonical checkpoint. No live providers, source implementation, merges, push, deployments or hardware access. Respect other concurrent owners' untracked files.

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
