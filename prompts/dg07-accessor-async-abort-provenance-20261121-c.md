@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane follow-up
Parent OCP: DG07-BODY-ACCESSOR-REREAD-20261121-A
Pinned baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a
Pinned candidate (read-only): 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5
HOST ONLY. Use a fresh isolated worktree at the pinned baseline; read candidate from Git objects only. Original checkout and candidate remain read-only. Do not change production source, shared tests, or sibling reports. No network, browser, device, CI, deploy, commit, push, tag, or legacy next.md. Use deterministic host-local Node tests only. Do not repeat parent cases: stable getter control, second-callable switch, number/undefined second-read failure, second-read getter throw, or baseline JSON-only behavior. Create only your own uniquely named test/report pair.

# DG07-BODY-ACCESSOR-ASYNC-ABORT-20261121-C — selected second-callable rejection provenance

Exclusive ownership: verify error normalization when the candidate's second-read callable is selected and returns a rejected Promise with an AbortError. Do not re-test synchronous method throws, first-read access throws, true-deadline timing, or parent accessor value variants.

## Goal
Using only candidate and baseline `web/analysis.mjs` bytes loaded from the pinned Git objects, shape the response getter so the first read yields a decoy callable and the second yields an async callable that rejects with a deliberately constructed AbortError. Observe whether the abort signal itself is aborted, whether the candidate converts the error to its public timeout Error, whether the first callable is untouched, and whether the second callable receives the response as `this`. Record original and final error name/message/cause/identity where observable.

## Acceptance
- At least 2 deterministic Node tests: second-read selected async callable rejecting AbortError, and second-read selected async callable rejecting a non-AbortError. Assert actual signal state and original/final error identity/tuple in both.
- Confirm the selected callable is the second getter result and has `this === response`.
- SHA-256 both pinned module byte streams before import; cite candidate lines 638–646 and baseline success lines 627–628.
- Create only `tests/09-body-accessor-async-abort-provenance.mjs` and `docs/release-review/09-body-accessor-async-abort-provenance.md`.
- Run the named file with `node --test`; report Node version and exit code.
- No production source or parent artifacts changes; no network access.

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
