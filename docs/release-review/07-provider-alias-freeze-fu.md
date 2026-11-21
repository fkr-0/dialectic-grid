# DG07 provider alias freeze follow-up (host only)

OCP: DIALECTIC-GRID-20261121-03-FREEZE-RECOVERY-4D20D5-20261121-C99E18
Parent: DIALECTIC-GRID-07-HISTORY-MUTATION-PROVIDER-REPORT-ALIAS-20261121-4D20D5

## Reproduction

`node docs/release-review/07-provider-alias-freeze-fu.test.mjs`

The standalone test loads each exact Git blob via `git show SHA:web/analysis.mjs` into a Node data URL, fixes `generatedAt`, uses no endpoints and asserts observed alias mutation. Node v26.13.1. Six cases per SHA, 12 records, exit 0.

## Provenance

- Baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`, `web/analysis.mjs:484-524`: report constructed mutable, passed as `localReport: report` at line 522, then `semanticProvider` assigned after await.
- Candidate `7f07e44`, `web/analysis.mjs:525-536`: line 528 passes `localReport: report` and assigns `semanticProvider`; catch at lines 529-534 assigns `semanticProvider=null`, `providerError`, and `engine.mode=local`.
- `web/analysis.mjs:643-648` baseline JSON and Markdown converters require `schema`; they operate on returned report.
- `web/app.mjs:439-471`: UI stores only successful returned analysis; export buttons depend on that report, and conversion/download exceptions are not caught by export handlers.

## Outcome matrix

| Case | Alias mutated | Outcome both SHAs | JSON SHA256 | Markdown SHA256 |
|---|---|---|---|---|
| plain-mutate | yes | hybrid success, tainted title | 02e502fb22cfe9463e8f43aa1e4721c52df09ffc32b5cc3cd3aaebe53efffc56 | b8b7b661ace22bfd1fc22e1eab536b59daad6be1723de54767a7403bda91ed95 |
| shallow-freeze | yes | TypeError setting semanticProvider; no returned export | unavailable | unavailable |
| deep-freeze | no | TypeError setting semanticProvider; no returned export | unavailable | unavailable |
| readonly-clone | no | hybrid success | db48bc6c11c54a04c14a8a02e6984e1b69911b9b8f0e0a4c6ae6c1059f489606 | afba9a17b68906db42d71ffb8358ddc10b3ba7b196a3456c146ad74009a622c8 |
| null-prototype | no | hybrid success | db48bc6c11c54a04c14a8a02e6984e1b69911b9b8f0e0a4c6ae6c1059f489606 | afba9a17b68906db42d71ffb8358ddc10b3ba7b196a3456c146ad74009a622c8 |
| deep-freeze-throw | no | baseline throws provider error; candidate throws assignment TypeError; no export | unavailable | unavailable |

For all six cases above, each SHA yielded the same hashes where a report returned; errors differ in the final case. JSON/Markdown hash entries are independent output hashes, not one combined hash. Missing hashes indicate no returned report, not an empty export. Counters: 12 runs; 6 returned reports with both exports (3 per SHA); 6 runs with no returned report (3 per SHA). Four shallow/deep freeze runs fail on semanticProvider assignment; the deliberate failure run differs by SHA (baseline provider error, candidate catch assignment TypeError).

## Classification

1. **Integrity failure**: original mutable alias allows provider to change nested `grid.title`, poisoning exported content.
2. **Shallow freeze inadequate**: nested grid remains mutable, and freezing report prevents framework completion.
3. **Deep freeze availability regression**: provider cannot alter nested report, but framework assignment of `semanticProvider` fails.
4. **Read-only cloned DTO viable in tested scope**: provider gets distinct frozen object and framework retains mutable report.
5. **Null-prototype clone isolates identity, not immutable**: provider can mutate its copy, but this run cannot prove resilience to accessor/proxy side effects.
6. **Error recovery mismatch**: candidate catches provider errors but a frozen report causes its catch handler to throw again.

## Limits

No browser, UI DOM, network, real provider, timing races, accessor/proxy mutation, circular references or nested identity sentinels tested. No source implementation edits. This proves behavior for the supplied self-contained deterministic cases only. Candidate short SHA should be expanded and provenance line mapping independently checked before integration.
