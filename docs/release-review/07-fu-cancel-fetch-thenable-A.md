# DG07 hostile fetch thenables — pinned verification

- Canonical OCP: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-FETCH-THENABLE-20261121-20261121-FA8648`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Only owned files: this report and `07-fu-cancel-fetch-thenable-A.test.mjs`.
- Command: `node --test docs/release-review/07-fu-cancel-fetch-thenable-A.test.mjs`
- Observed: 8/8 pass, 0 fail, 0 stderr, 0 unhandledRejection; every fixture has one provider timer and one clear.
- Scenario outcomes: then-getter throw → "hostile then getter"; double resolve → HTTP 429 first; double reject → "first rejection"; ok getter throw → "hostile ok getter"; status getter throw → "hostile status getter"; text getter reentrancy → HTTP 503; text AbortError getter → HTTP 503; late fetch thenable AbortError rejection → timeout.
- The text access reentrancy probe dispatches a synchronous, non-abort event on the actual AbortSignal while the getter runs; it does not simulate a true timer abort.
- Late thenable remains pending after timeout signal until the thenable rejects. Therefore **timeout signal ≠ bounded completion** when fetch ignores abort.
- No provider calls, hardware or production edits.
- Listener balance: one explicitly attached diagnostic abort listener per fixture, intentionally not removed because owned by fixture; provider itself attaches no explicit abort listener. The oracle does **not** prove native fetch listener balance.
- Reproduction transcript was obtained with Node's test runner and process-isolated child fixtures. Wall clock ~970 ms for eight fixtures.
- Gaps: pathological user-defined thenables can still hang forever; native-fetch internals and actual simultaneous scheduling are UNKNOWN in this oracle.

## Canonical OCP dispatch transcript

Three distinct prompts were cataloged, admitted as priority-75 tasks, and explicitly dispatched through `chatgpt-ops task dispatch ... --json`.

| OCP task | Prompt ID | Dispatch result |
| --- | --- | --- |
| `DIALECTIC-GRID-DG07-FETCH-THENABLE-FU-B-NESTED-20261121` | `dg07-fetch-thenable-nested-b-20261121` | Refused (exit 1): `chatgpt/1` window `774438108` requires one safe target removal; zero recyclable |
| `DIALECTIC-GRID-DG07-FETCH-THENABLE-FU-C-ACCESSOR-20261121` | `dg07-fetch-accessor-mutation-c-20261121` | Refused (exit 1): `chatgpt/0` window `774437957` requires one safe target removal; zero recyclable |
| `DIALECTIC-GRID-DG07-FETCH-THENABLE-FU-D-SPOOF-20261121` | `dg07-fetch-aborterror-spoof-d-20261121` | Refused (exit 1): `chatgpt/0` window `774437957` requires one safe target removal; zero recyclable |

No browser-target removals, forced retries or capacity growth attempted. These are **queued but not confirmed delivered**. The complete individually delimited runnable prompt texts below preserve the follow-ups for capacity-safe later dispatch.

## Three independent operator follow-up prompts

Each prompt below is independently executable as a canonical ChatGPT ABC/OCP task. The markers delimit prompt payloads for operator catalog ingestion.

<!-- PROMPT-1-START -->
@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane execution

- Unique follow-up OCP identity: `DG07-FETCH-THENABLE-FU-B-NESTED-ASSIMILATION-20261121`
- Parent: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-FETCH-THENABLE-20261121-20261121-FA8648`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`

Independently falsify nested thenable assimilation (thenable resolving another thenable), throwing nested then getter, and self-resolution, using pinned web/analysis.mjs. Own only docs/release-review/07-fu-fetch-thenable-nested-B.test.mjs and matching .md. Assert one settlement, no unhandledRejection, timeout signal precedence only after deadline, timer balance and SHA256. Host-only, no source edits/live providers.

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
<!-- PROMPT-1-END -->

<!-- PROMPT-2-START -->
@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane execution

- Unique follow-up OCP identity: `DG07-FETCH-THENABLE-FU-C-ACCESSOR-MUTATIONS-20261121`
- Parent: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-FETCH-THENABLE-20261121-20261121-FA8648`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`

Independently test response.ok/status/text mutable accessor order and getters that mutate other accessors or enqueue microtasks. Own only docs/release-review/07-fu-fetch-accessor-mutation-C.test.mjs and matching .md. Verify exact getter invocation counts, one terminal error, no unhandledRejection, timer balance and pinned SHA256; no source edits or live providers.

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
<!-- PROMPT-2-END -->

<!-- PROMPT-3-START -->
@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane execution

- Unique follow-up OCP identity: `DG07-FETCH-THENABLE-FU-D-ABORTERROR-SPOOF-20261121`
- Parent: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-FETCH-THENABLE-20261121-20261121-FA8648`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`

Independently test attacker-defined AbortError from fetch/thenable before and after timer deadline, including non-Error objects and hostile name getter. Own only docs/release-review/07-fu-fetch-aborterror-spoof-D.test.mjs and matching .md. Distinguish observed classification from intended timeout dominance, assert one outcome and no unhandledRejection, record gaps and SHA256. Host-only; no source edits or live providers.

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
<!-- PROMPT-3-END -->
