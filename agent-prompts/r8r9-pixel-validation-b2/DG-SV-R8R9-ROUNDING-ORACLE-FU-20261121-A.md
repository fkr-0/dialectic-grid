# DG-SV-R8R9-ROUNDING-ORACLE-FU-20261121-A

Parent OCP: DIALECTIC-GRID-DG-SV-R8R9-PIXEL-VALIDATION-20261120-B2-20261120-1C3424
Project: dialectic-grid. Unique ownership: independent numeric oracle review only.
HOST ONLY; original source READ ONLY. No browser/GPU/npm/network Git/deploy/device. Do not edit production code or the parent report. Inspect baseline 25b4265, candidate agent/dg-scene-view-oracle-20261120, and docs/reviews/scene-view-r8r9-pixel-validation-b2.md.

## Goal
Independently recompute every numeric CSS×DPR conversion in the B2 report. Focus on IEEE-754 finite checks, positive-domain Math.round/ties-up semantics, fractional CSS dimensions, product overflow, round-to-zero, and equality at/just beyond the proposed MAX_SIDE=8192 and MAX_PIXELS=16,777,216. Determine whether each tuple and scale is arithmetically correct; distinguish proposed limits from platform facts.

## Ownership / output
Write only docs/reviews/scene-view-r8r9-rounding-oracle-fu-20261121-a.md. Do not modify source, fixtures, existing reports, or sibling files. Cite candidate/baseline path:line evidence for what is and is not implemented. Include an independently computed table with at least 12 positive, negative, non-finite, fractional and boundary cases, a rounding-policy statement, and any counterexample to B2. No dynamic-test claims; show formulas and hand-verifiable calculations only.

## Acceptance
- Verify all B2 tuples independently; call out precision/tie concerns rather than silently fixing them.
- Check both axes, not only width; check zero/negative CSS width and height.
- Test exact cap equality and first rejected integer values for each cap.
- State clearly that the conversion function is proposed, not observed implementation, unless immutable source evidence proves otherwise.
- Finish with an agent_checkpoint under your exact unique task ID and list any justified follow-up.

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
