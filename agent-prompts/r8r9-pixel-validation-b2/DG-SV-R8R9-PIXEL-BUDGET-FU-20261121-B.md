# DG-SV-R8R9-PIXEL-BUDGET-FU-20261121-B

Parent OCP: DIALECTIC-GRID-DG-SV-R8R9-PIXEL-VALIDATION-20261120-B2-20261120-1C3424
Project: dialectic-grid. Unique ownership: pixel-budget policy and boundary semantics only.
HOST ONLY; original source READ ONLY. No browser/GPU/npm/network Git/deploy/device. Do not edit production code or the parent report. Inspect baseline 25b4265, candidate agent/dg-scene-view-oracle-20261120, and docs/reviews/scene-view-r8r9-pixel-validation-b2.md.

## Goal
Independently evaluate the proposed MAX_SIDE=8192 / MAX_PIXELS=16,777,216 limits as a deterministic application policy. Do not claim these are browser or GPU guarantees. Derive exact accepted/rejected boundary inputs, overflow-safe product comparisons, aspect-ratio extremes, very thin surfaces, and the distinction between arithmetic preflight and runtime allocation success. Identify policy alternatives only when grounded in source evidence or clearly marked as recommendations.

## Ownership / output
Write only docs/reviews/scene-view-r8r9-pixel-budget-fu-20261121-b.md. Do not modify source, fixtures, existing reports, or sibling files. Provide at least 12 exact boundary tuples including both dimensions, product equality, first-over-limit values, and mixed high/low dimensions. Cite every project-derived fact with source:line references. Include a short decision matrix for side cap vs area cap vs memory budget, and explicit unknowns.

## Acceptance
- Demonstrate that each proposed cap can be checked without integer overflow or unsafe allocation.
- Explain whether checking rounded or raw dimensions changes boundary behavior.
- Cover dimensions whose rounded value is 0 or 1, and both horizontal and vertical orientation.
- Keep all caps explicitly normative/proposed until approved by the renderer owner.
- No dynamic-test claims; static arithmetic only.
- Finish with an agent_checkpoint under your exact unique task ID and justified follow-ups.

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
