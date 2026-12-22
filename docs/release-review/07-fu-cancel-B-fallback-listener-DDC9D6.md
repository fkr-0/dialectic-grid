# DG07 JSON-only fallback listener cleanup oracle

- OCP: `DIALECTIC-GRID-20261121-DG07-INTEGRATION-FALLBACK-LISTENER-ORAC-20261121-993E3A`
- Unique follow-up: `DG07-CANCEL-B-INTEGRATION-FU-FALLBACK-LISTENER-20261121-DDC9D6`
- Parent: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-INTEGRATION-20261121-DDC9D6`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: isolated test model and report only. No product source or network provider changes.

## Evidence

The pinned `web/analysis.mjs` awaits `response.json()` on success or `response.text()` on HTTP failure, after fetch fulfillment, without racing body consumption against abort. The original integration test establishes a 503 text-hang; this independent test establishes the **200 JSON-only hang**. At 5 ms timeout, the signal becomes aborted, but after 45 ms the caller is still pending. This is a counterexample to bounded caller completion; it does not depend on streaming.

Candidate model results: pre-aborted calls do not attach a listener or consume body; successful JSON removes one attached listener; abort-ignoring JSON and text remain caller-bounded with exact add/remove balance (1/1, active 0). A process-isolated Node `--unhandled-rejections=strict` oracle observes no warning or nonzero exit after a late rejection of the abandoned body promise. This proves only the particular Promise.race configuration tested, not every adversarial thenable.

## Exact test transcript

```text
✔ already aborted before consumption registers no listener or invokes json (3.763189ms)
✔ successful JSON-only fake removes exactly one listener (0.72779ms)
✔ never-settling json ignoring abort is caller-bounded and listener-balanced (6.37237ms)
✔ never-settling text ignoring abort is caller-bounded and listener-balanced (5.647322ms)
✔ late rejection of abandoned JSON promise does not produce unhandled rejection warning (112.554775ms)
✔ pinned production JSON-only fake ignoring abort remains pending: counterexample (47.081946ms)
ℹ tests 6
ℹ suites 0
ℹ pass 6
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 259.007802
```

Command: `node --test docs/release-review/07-fu-cancel-B-fallback-listener-DDC9D6.test.mjs` (exit 0).

## Bounded integration patch design (not applied)

1. Before invoking `json()`/`text()` on fake responses without stream reader, check `signal.aborted`; register a once-only abort rejection listener, then recheck the signal before consumption.
2. Use `Promise.race([Promise.resolve().then(consume), abortPromise])` and remove that exact listener in `finally` on success, rejection and timeout. The race attaches rejection reactions to the body promise even after abort wins.
3. Preserve the provider's current status-specific error policy; on non-2xx, retain HTTP status despite missing, overflowing or failed diagnostic text. Bound fallback diagnostic size, noting that a Promise race alone cannot cap the memory or work of an uncooperative fake.
4. Keep streaming reader cancellation on the separate branch, with cancel-once and swallowed cancel failures. Do not await untrusted cancellation.
5. Test hostile signal/listener methods, getter side effects and thenable assimilation before treating the proposed helper as production-ready.

## Remaining uncertainty

- No general guarantee that a fake which ignores abort stops its internal work or resource allocation.
- Hostile `addEventListener`/`removeEventListener` implementations and synchronous accessor/getter throws need further independent tests.
- Native Fetch/Response stream behavior and abort-listener ownership are separate oracles elsewhere in the campaign.
- The parent candidate is a model, not a merged production fix.

## Campaign operator handoff

Observed `chatgpt-ops status`: `operator.admission.allowed=false`, reason `no free abc window`; five fleet windows were leased and at or near their 16-tab cap, with host memory about 91.75%. No browser growth, cleanup or duplicate OCP dispatch was attempted. Additionally, this task's exact write scope permits only the two files named above, so creating three independent prompt files would violate ownership. The following fully specified prompt bodies are preserved here for an authorized operator to materialize as three uniquely named prompt files and dispatch via `chatgpt-ops run` after capacity and scope authorization. **These are NOT dispatched OCP tasks.**

### Prompt 1: `DG07-FALLBACK-SYNC-ACCESSOR-FU-DDC9D6-A`

```text
# DG07-FALLBACK-SYNC-ACCESSOR-FU-DDC9D6-A
Project: dialectic-grid. Parent OCP: DIALECTIC-GRID-20261121-DG07-INTEGRATION-FALLBACK-LISTENER-ORAC-20261121-993E3A. Pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a.
Falsify synchronous throwing json/text accessors and inherited property getters for JSON-only fallback; independently test one-consumption, listener add/remove parity, pre-abort and post-settlement abort. Own only docs/release-review/07-fallback-sync-accessor-DDC9D6-A.{test.mjs,md}; node --test and SHA256; no source edits, no live provider.
Checkpoint exact assigned OCP identity; do not treat receipt as completion.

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
```

### Prompt 2: `DG07-FALLBACK-ABORT-REGISTER-FU-DDC9D6-B`

```text
# DG07-FALLBACK-ABORT-REGISTER-FU-DDC9D6-B
Project: dialectic-grid. Parent OCP: DIALECTIC-GRID-20261121-DG07-INTEGRATION-FALLBACK-LISTENER-ORAC-20261121-993E3A. Pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a.
Falsify abort interleaving exactly during addEventListener registration using a hostile deterministic AbortSignal shim, plus removeEventListener throwing. Model clear failure policy and count attempts. Own only docs/release-review/07-fallback-register-race-DDC9D6-B.{test.mjs,md}; isolated child rejection check and SHA256; no source edits.
Checkpoint exact assigned OCP identity; do not treat receipt as completion.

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
```

### Prompt 3: `DG07-FALLBACK-LATE-REJECT-FU-DDC9D6-C`

```text
# DG07-FALLBACK-LATE-REJECT-FU-DDC9D6-C
Project: dialectic-grid. Parent OCP: DIALECTIC-GRID-20261121-DG07-INTEGRATION-FALLBACK-LISTENER-ORAC-20261121-993E3A. Pinned HEAD 25b4265de3afcd0847f22a4fe389b73e6662857a.
Independently falsify late-rejection and thenable assimilation after abort across json/text fakes; process-isolated --unhandled-rejections=strict, synchronous thenable throws, delayed rejection, and finite deadline. Own only docs/release-review/07-fallback-late-reject-DDC9D6-C.{test.mjs,md}; exact test transcript and hashes; no source edits.
Checkpoint exact assigned OCP identity; do not treat receipt as completion.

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
```

