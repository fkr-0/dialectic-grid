# DG07 provider localReport identity / nested alias review

- OCP: `DIALECTIC-GRID-07-HISTORY-MUTATION-PROVIDER-REPORT-ALIAS-20261121-4D20D5`
- Unique follow-up: `DG07-HISTORY-MUTATION-PROVIDER-REPORT-ALIAS-20261121-A`
- Parent: `DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-MUTATION-PROMPT-20261121-B17F45`
- Host-only; fresh managed isolated worktree on `25b4265de3afcd0847f22a4fe389b73e6662857a`; candidate `7f07e44` read via immutable `git show`, no source edits.
- Verdict: **VULNERABLE on both pins**. The provider receives the exact mutable `report` object as `localReport` inside `analyzeGrid` (`web/analysis.mjs:520-522` in baseline; candidate near 520-530). The response sanitizer only constrains the provider *return value*, not side effects against this shared reference. The candidate's error fallback does not undo mutations.
- Baseline and candidate results, including each JSON/Markdown SHA256, are byte-for-byte equal in the deterministic probe. This proves the tested alias boundary did not improve in the candidate; it does not cover all possible provider implementations.

## Six-case deterministic matrix

| Provider action | localReport corruption | JSON SHA256 | Markdown SHA256 | Outcome |
|---|---|---|---|---|
| `grid.title='FORGED-GRID'` | grid metadata | `43379bd80f22…b27106c12` | `ee76c91f10a1…d778286` | returned hybrid report, both exports changed |
| `totals.cells=9999` | totals count | `c37f126f4013…15eebc9` | `b09b1b09f4fa…aeb94a017f61032285361a9086e0dea7b282f3` | returned hybrid report, both exports changed |
| `cells[0].thesis='FORGED-CELL'; strength.score=0` | nested cell and score | `5e840186276b…12501392` | `34708b64bc9a…82f012b3a` | returned hybrid report, both exports changed |
| `summary='FORGED-SUMMARY'` | top-level summary | `9705e4fceec5…2525a7672437254d` | `b640b6cad760…54b55b40d361` | returned hybrid report, both exports changed |
| `Object.freeze(localReport)`, then mutate nested grid | top-level freeze, nested grid still mutable | none | none | `TypeError` assigning `semanticProvider` |
| recursive `Object.freeze(localReport)`, then mutate grid | nested mutation rejected | none | none | `TypeError` assigning `semanticProvider` |

**Counters per revision:** 6 cases; 4 corrupted JSON reports; 4 corrupted Markdown reports; 2 analysis failures; 1 caught nested mutation error. In the shallow-frozen case the grid modification succeeds but the report never returns; in the deep-frozen case the mutation throws before the return assignment fails.

## Reproduction and evidence

Run without browser, dependencies, external endpoints, or worktree checkout changes:

```sh
TEST_REVISION=25b4265 node docs/release-review/evidence/07-provider-report-alias-probe.mjs
TEST_REVISION=7f07e44 node docs/release-review/evidence/07-provider-report-alias-probe.mjs
```

- `docs/release-review/evidence/07-provider-report-alias-probe.mjs`: deterministic fixture, six cases, per-case hashes; loads each pinned source from `git show` as a data URL.
- `docs/release-review/evidence/07-provider-report-alias-25b4265.json`: SHA256 `97dc99f58260c7ca0066576ae7b13a165107023161d7c2f6f3bee62b95cf15cd`
- `docs/release-review/evidence/07-provider-report-alias-7f07e44.json`: SHA256 `543ef4e0d3ed87405d1fd72daddf365289ef84a00a7bdde7c4fd00deb7ef6c96`
- Unmutated hybrid provider JSON: `a3d0f88fd90dac371f6d7f780e6c880074233f4ff28de03024bbaf504f431f20`; Markdown: `89839fe7e9c8b3b56930aed5976ee413b03d1b20fe467fbfd0fe67645849f6f8` on both pins.

## Canonical ABC follow-up receipts

Native `chatgpt-ops run ... --project dialectic-grid --priority 80` exited 0 and reported three distinct `sent -> running` receipts (delivery, **not completion**):

- `b12c4` — `DG07-PROVIDER-ALIAS-DESCRIPTOR-20261121-4D20D5-A`
- `cea95` — `DG07-PROVIDER-ALIAS-SNAPSHOT-20261121-4D20D5-B`
- `8c4ad` — `DG07-PROVIDER-ALIAS-FREEZE-20261121-4D20D5-C`

Each prompt copies the mandatory recursive delegation contract and has independent evidence/doc ownership. The operator must still collect and verify their future checkpoints.

## Interpretation / fix seam (no implementation)

The robust boundary is a separately allocated, deeply immutable provider-facing DTO, leaving the live report writeable for `semanticProvider` and fallback/error fields. Merely freezing the live report breaks completion. Copy `snapshot` too if the provider is untrusted; inspect all non-plain object getters/proxies during isolation. After an awaited provider call, validate run/workspace identity independently before installing results in the UI; that is owned by other follow-ups and not established here.

## Scope and confidence

These are genuine Node host-only executions against exact committed `web/analysis.mjs` bytes; no browser, network, GPU, npm, device, UI concurrency, or provider endpoint was used. Hashes are of serializations, not filesystem export actions. The test establishes mutation of returned report and serialized exports, not the state of real browser download buttons or historic report persistence. Three narrower independent follow-ups are defined in `prompts/20261121-0*-4d20d5.md`; their delivery/closure must be verified separately.
