# Prove preference validation and persistence failure boundaries

Unique follow-up identity: `DG-SV-PREF-INVALID-PERSISTENCE-FU-20261120-19BC8D-A`
Parent: `DIALECTIC-GRID-DG-SV-SEMANTIC-PREF-TEARDOWN-20261120-C-20261120-19BC8D`
Repository: dialectic-grid. Baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`. Candidate `agent/dg-scene-view-oracle-20261120`.

## Goal
Independently verify textScale NaN/Infinity/zero/negative/huge, unknown set keys, OS preference precedence and storage-denied/remount defaults; distinguish declared types from actual implementation and untested accessibility. Produce at least 12 static falsification cases.

## Scope and authority
HOST ONLY; original application source strictly read-only. No browser/GPU/npm/network Git/deploy/device/source or Git mutation. Own exclusively `docs/reviews/scene-view-preference-validation-fu.md`, preserve all other files. Use `docs/reviews/scene-view-preference-teardown-independent.md` as a hypothesis, independently inspect `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`, and exact `/home/user/code/arcade-runtime/src/ui.d.ts`, `src/sprites.d.ts`, `src/index.d.ts`.
Verify baseline with `git rev-parse HEAD`; inspect declarations with `nl -ba` and candidate with `git show ... | nl -ba`. No production tests or browser claims. Cite exact file:line for every finding. Include reproducible HOST-only static commands and **actual outputs**, own report SHA/diff and explicit remaining questions. Finish with `agent_checkpoint` under your exact canonical OCP task ID; follow-ups should be nonduplicative.

## Acceptance
- Distinguish API declarations, proposed adapter obligations and untested accessibility.
- At least twelve independently reasoned and falsifiable static cases with inputs and expected behavior.
- Only own report file changed; no source/Git mutation.
- Report SHA, diff and exact observed host command exit/output, with a final OCP checkpoint.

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
