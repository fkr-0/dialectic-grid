# DG07-EQUAL-ABORT-CLASSIFIER-20261121-C — independent analyzeGrid error-classification seam

Parent OCP: DIALECTIC-GRID-ABORT-PROVENANCE-20261120-312731.
Repo: dialectic-grid. Your exclusive ownership is the `analyzeGrid()` integration/error-report seam. Do not duplicate fetch or response-body tests.

## Safety / provenance
HOST ONLY. Original checkout `/home/user/code/dialectic-grid` is read-only. Use a fresh isolated worktree rooted at baseline `25b4265de3afcd0847f22a4fe389b73e6662857a` for baseline comparison and candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` only for reading. Do not edit production source, shared tests, or sibling reports. No network, browser, device, git commit/push/tag, CI, deploy, or legacy `next.md`. Use only host-local deterministic Node tests. Use an exclusive output file named below.

## Goal
Independently verify how arbitrary providers and `createOpenAICompatibleProvider()` failures are classified by `analyzeGrid()` at candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`. Compare with baseline only as needed to state behavior differences. Distinguish direct custom-provider AbortError, ordinary network Error, deadline-origin cancellation, and the provider wrapper's transformed error. Verify local results remain available, `semanticProvider` is null on failure, `engine.mode` fallback, and exact `providerError` text. Do not infer deadline provenance from error name alone.

## Acceptance and evidence
- Create only `tests/07-equal-abort-classifier-followup.mjs` and `docs/release-review/07-equal-abort-classifier-followup.md` in your isolated worktree.
- At least 5 deterministic tests: direct custom AbortError with no timer, custom typed timeout, ordinary network failure, real provider-wrapper deadline abort, provider-wrapper transport AbortError without timer. Assert exact report values and retained local report invariants.
- Record precise source line refs, command, node version, candidate SHA/module hash, test exit, exact error objects/providerError strings, and a minimal typed timeout/cancellation contract.
- No production source edits. Do not edit any shared test/report or sibling-owned path. Identify whether the classifier alone can fix the bug without provider changes, and justify.
- Complete with durable `agent_checkpoint` for your actual OCP task ID and artifact references; inspect worker result and followups.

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