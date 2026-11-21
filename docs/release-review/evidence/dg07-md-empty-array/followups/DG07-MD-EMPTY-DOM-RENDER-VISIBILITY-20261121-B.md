# DG07-MD-EMPTY-DOM-RENDER-VISIBILITY-20261121-B
Unique follow-up identity: DG07-MD-EMPTY-DOM-RENDER-VISIBILITY-20261121-B
Parent: DIALECTIC-GRID-EMPTY-ARRAY-20261120-957DFA
Repo: dialectic-grid; priority 75.

## Ownership
Host-only. Read-only source: baseline 25b4265de3afcd0847f22a4fe389b73e6662857a and implementation 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5. Use a fresh isolated worktree based on 7f07e44. Do not modify source files, implementation or tests shared with sibling tasks. No browser, GPU, npm, devices, endpoints, network Git, pushes, CI, releases, deployment, destructive cleanup, or next.md. Do not access the dirty shared checkout for writes. Own only your unique report and evidence paths named below. Check existing OCP tasks before any follow-up.
Exclusive owned outputs:
- docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-DOM-RENDER-VISIBILITY-20261121-B.md (this prompt is immutable; do not rewrite it)
- docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-DOM-RENDER-VISIBILITY-20261121-B-report.md
- docs/release-review/evidence/dg07-md-empty-array/followups/DG07-MD-EMPTY-DOM-RENDER-VISIBILITY-20261121-B/ (fake-DOM harness and output)

## Objective
Independently verify the browser application's semanticProvider DOM visibility policy for empty arrays. This is a render-seam audit only: do not re-run the Markdown exporter tests, and do not use a real browser or web endpoint. Determine precisely which parent heading, summary text, field headings, and list/empty-state rows appear for all-five-empty, each individually-empty, sparse mixed, and all-populated array combinations. Compare the static implementation at baseline 25b4265 and implementation 7f07e44.

## Required method
1. Read both operator/fleet skills named below. Inspect canonical OCP tasks for duplicate render-seam work before any follow-up.
2. Inspect web/app.mjs exact renderAnalysis semanticProvider branch and relevant helpers, and prove whether the source is identical across the two pinned commits.
3. Build a deterministic host-only minimal fake DOM compatible with the exact code path or a narrowly extracted pure harness faithful to the source. Do not run a browser, browser automation, app server, endpoint, GPU, or npm.
4. Exercise at least 8 cases including each single-empty field, all five empty, all nonempty, plus two mixed combinations. Record node/tag/text counts and exact heading visibility. Ensure objects and string items are represented as production does.
5. Quantify parent section visibility independently from per-array heading/list visibility. Identify any misleading UX (e.g. visible parent heading with summary but no field headings) as presentation policy, not JSON data loss.
6. Include mutation-negative controls that fail if the render loop drops a nonempty field or renders an empty-field heading unexpectedly.
7. Record exact source line references, baseline/implementation commits, blob IDs, SHA256, Node version, command and machine-readable results. No source edits. Provide durable agent_checkpoint for actual task ID.

## Acceptance
- Eight or more deterministic render cases executed without browser/npm.
- Per-case heading and node-visibility table plus aggregate ratios.
- Prove whether baseline and implementation DOM behavior is byte/behavior-identical at the relevant lines.
- Separate parent semantic-provider section and summary visibility from five field-specific headings.
- Verifiable test runner, raw output and hash manifest; no modifications outside exclusive paths.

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
