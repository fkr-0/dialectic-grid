# DG07 history — nested advisory alias and accessor verification

- OCP: `DIALECTIC-GRID-07-HISTORY-MUTATION-NESTED-ADVISORY-ALIAS-20261121-412468`
- Follow-up identity: `DG07-HISTORY-MUTATION-NESTED-ADVISORY-ALIAS-20261121-A`
- Parent: `DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-MUTATION-PROMPT-20261121-B17F45`
- Host only; original 25b4265de3afcd0847f22a4fe389b73e6662857a; candidate 7f07e44. Source files untouched.
- Reproduce: `node docs/release-review/07-history-advisory-alias.test.mjs` (six deterministic cases, exit 0, Node ESM).
- Fixture SHA-256: `9ff49072e6872fcbfdabb1a1d876bdf96c3e23fe7f5abe20e7fd0c41c00b295c` (initial test file; recalculate if edited).

## Source provenance

Baseline `web/analysis.mjs:450-476`: arrays sliced to 80, strings excerpted to 4000; advisory object entries limited to 20 and primitive-valued properties; nested objects/arrays omitted. `Object.entries(item)`, `value.summary`, and array `.slice/.map` invoke accessors and potentially user-controlled methods. `analyzeGrid:522` gives provider the actual report and snapshot references, not clones. `web/app.mjs:439-456` catches failed analysis, but does not replace an earlier result on rejection.

Candidate `7f07e44` adds response shape checks and catches provider exceptions into `providerError` with `engine.mode='local'`; it does **not** clone/freeze the report/snapshot passed to provider and retains shallow advisory item sanitization. This is source comparison, not a candidate runtime test. The candidate preserves local results after provider exceptions **only as initially constructed**, not necessarily after in-place mutation by the failing provider.

## Six baseline runtime cases

| Case | Result | Observable boundary |
|---|---|---|
| Nested advisory object and array | resolved, hybrid | `nested` and `arr` dropped from sanitized advisory object; `note` retained |
| Provider mutates `localReport.grid` and nested `cells[0].structure.unsupportedClaims` | resolved, hybrid | Returned local report contains injected structure and replaced grid title; sanitizing *provider output* offers no protection |
| Provider mutates `snapshot.cells[0].thesis` | resolved, hybrid | Caller-owned snapshot changed; report derived before invocation is independently calculated |
| `summary` getter throws | rejected, `Error:getter exploded` | Baseline throws after provider returns; candidate's catch is expected to produce local-mode report, subject to runtime verification |
| Retained `localReport` mutated after `analyzeGrid` resolves | resolved, hybrid | SHA of returned report changes **after return**, without rerun; JSON/Markdown reflect the mutated report |
| Malformed advisory entries plus enumerated getter throwing | rejected, `Error:item accessor` | Nonobject entries are replaceable with notes, but hostile item getter aborts all baseline analysis; candidate catch changes this into local fallback, not necessarily integrity preservation |

Runtime checks: 6 cases, assertions pass; two intentional provider accessor failures produce rejected promises. Deterministic timestamp `2026-11-21T00:00:00.000Z`.

## Selected SHA-256 evidence

- Case 1 report SHA (pre/post): `a51e347c881ef9a14907a9e5883541f8cfe29908fcb7f6a39974b3f7c9ddc691`.
- Case 2 report SHA: `e0f7114b1c49e81dae5df65678327b879604d0efd0db3f63fe96e499042e497c`; exporter JSON SHA `caa4e550f192f5e1d77e3dbde6d877d26b81aa8c13200a665bd07ed8bedf5f56`.
- Case 4 rejected, so no report/export SHA exists.
- Case 5 report before `622c84e7a91c8b2ad02c34eeffd52db6c5e91b1c49b597222cb0b52cf2b1a6ac`, after `4ec4c7f3b25c0fefaf08c80cdee9674dc16d44db89c2f015b7da66935f715ee1`; post-mutation JSON SHA `c1ac3e4ea62e23d23773d208575111875618e66996be91a891b5ce770f5bd9d5`.
- Case 6 rejected, so no report/export SHA exists.

## Risk and limitations

**Confirmed:** Provider may corrupt the locally computed result through nested reference aliasing, and can mutate the already-returned result later. Accessor failures escape the baseline analysis; candidate handles throws but is not an immutability fix. **Not established:** actual browser user gesture/download behavior, candidate runtime parity, prototype/polymorphic proxy edge cases, and real external HTTP providers. No browser, network or endpoint used.

This lane makes no implementation change. Three independently scoped follow-ups should verify candidate fallback integrity under intentional mutation-then-throw, dynamic collection/proxy getter behavior, and retained-reference/export ordering without taking ownership of competing UI sink implementation.
