# DG07-EQUAL-ABORT-FETCH-20261121-A — independent fetch-stage provenance check

Parent OCP: DIALECTIC-GRID-ABORT-PROVENANCE-20261120-312731.
Repo: dialectic-grid. Your exclusive ownership is fetch-stage abort provenance only; do not duplicate the response-body or analyzeGrid classifier lanes.

## Safety / provenance
HOST ONLY. Original checkout `/home/user/code/dialectic-grid` is read-only. Use a fresh isolated worktree rooted at baseline `25b4265de3afcd0847f22a4fe389b73e6662857a` for baseline comparison and candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` only for reading. Do not edit production source, shared tests, or sibling reports. No network, browser, device, git commit/push/tag, CI, deploy, or legacy `next.md`. Use only host-local deterministic Node tests. Use an exclusive output file named below.

## Goal
Independently falsify the candidate fetch-stage classification in `web/analysis.mjs` at baseline `25b4265de3afcd0847f22a4fe389b73e6662857a` and candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`. Inject a transport-origin `AbortError` from `fetchImpl` before the deadline fires, and separately cause the real AbortController deadline callback to abort the same fetch promise. Capture the thrown error's exact `name`, `message`, and `code`, plus `signal.aborted` at rejection. Verify both commits in independent pinned worktrees.

## Acceptance and evidence
- Create only `tests/07-equal-abort-fetch-followup.mjs` and `docs/release-review/07-equal-abort-fetch-followup.md` in your isolated worktree.
- At least 4 deterministic tests including transport AbortError before deadline, actual timer-triggered AbortError, non-AbortError transport rejection, and a negative check proving the transport rejection did not cause the timeout signal to fire.
- Report exact command, Node version, baseline/candidate SHAs and module hashes, test exit status, every observed error tuple, and whether either commit distinguishes cancellation from deadline.
- Do not edit production source. Give the smallest defensible follow-up contract and name any edge cases not covered.
- Complete with a durable `agent_checkpoint` for your actual OCP task ID and artifact references. Inspect the result; receipt alone is not completion.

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