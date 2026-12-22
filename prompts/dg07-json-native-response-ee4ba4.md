# Test native Response against fake JSON-only adapter

Canonical unique identity: `DIALECTIC-GRID-07-FU-NATIVE-RESPONSE-20261120-EE4BA4-C`
Parent: `DIALECTIC-GRID-20261120-DG07-JSON-ADAPTER-CONTRACT-20261120-EE4BA4`
Project: dialectic-grid; pin source to 7f07e44; baseline 25b4265.

## Context
Read `docs/release-review/07-fu-json-adapter-contract.md` and `tests/web_json_adapter_contract.mjs`. Using Node native Response with synthetic bodies only (no network), contrast actual .text() and .json() and both-method precedence; test malformed JSON, valid primitive envelopes, advisory string containing Unicode and BOM, direct JSON-only mocks, and confidentiality of errors. Provide test-adapter migration guidance. Avoid duplicate stream-byte-budget investigation already queued.

## Scope and acceptance
Own only docs/release-review/07-fu-native-response.md and tests/web_json_native_response.mjs.
- Isolated detached worktree, original repository and implementation strictly READ ONLY; no other docs, tests, files or source changes. No network, CI, deployment, push, tag, hardware or live provider.
- Reproducible `node --test tests/<your-test-file>.mjs` with at least 5 distinctive assertions, exact observed outputs, explicit fake-vs-real distinctions, evidence and bounded follow-ups.
- Audit collisions with existing wire-json-fallback and stream-budget owners; no competing source modifications.
- Checkpoint using the exact OCP task identity; include path references, test counts and one receipt. Do not create legacy next.md.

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
