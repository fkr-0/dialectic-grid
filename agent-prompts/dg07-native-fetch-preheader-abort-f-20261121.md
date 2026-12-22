@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane execution

- Unique follow-up OCP identity: `DG07-NATIVE-FETCH-PREHEADER-ABORT-F-20261121`
- Parent OCP: `DIALECTIC-GRID-20261121-DG07-LISTENER-NATIVE-FETCH-CLEANUP-D-20261121-E2EFB6`
- Priority: 75

# Native abort before headers and disconnect oracle

Pinned baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`. Read `web/analysis.mjs`, `docs/release-review/07-fu-native-fetch-listeners-D.test.mjs` and matching note. Own only docs/release-review/07-fu-native-fetch-preheaders-F.test.mjs and .md. Distinguish a server that never sends headers, server closes prematurely, and client timed abort; observe signal listeners, fetch settle, request close and socket state independently using real native fetch on 127.0.0.1. Mandatory server socket cleanup. Acceptance: pass node --test, timing bounds, event counts, hashes and OCP checkpoint. No source edits or external provider.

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
