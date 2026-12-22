# DG07 descriptor/proxy follow-up C — host-only evidence

Task: `DIALECTIC-GRID-DG07-DESC-PROXY-20261121-C-20261121-8CFC43`

## Reproduction

From the isolated worktree at baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`:

    node tests/dg07_desc_proxy_fu.mjs

The test imports `git show SHA:web/analysis.mjs` directly as an ES module, asserts five deterministic cases per commit, and prints read traces, output lengths, and SHA-256 of exact UTF-8 output. No network or browser.

Source identities:

| Commit | SHA-256 of web/analysis.mjs |
| --- | --- |
| 25b4265de3afcd0847f22a4fe389b73e6662857a | 9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c |
| 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5 | 3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9 |

## Output SHA-256 (JSON / Markdown)

| Case | Baseline JSON | Baseline Markdown | Candidate JSON | Candidate Markdown |
| --- | --- | --- | --- | --- |
| local-get | f8b1a90fb991df9b36cb18e3b0d7f939db1e9bdaf8abefaf46af1a28378d7f49 | f5ef19874e98b0e9648485b5d11bcd6d8fe54cf6c707ed26abbcbcf86b3b3725 | b976ba53b1a3802eb6cf69cbf0647486bd7118cf | 5fa3a7270a44a264c3a8b4cb6060ab65e25c772107732f428c865ff64e9a2c55 |
| result-ownkeys | 2495de3d60f435b875cd916c218f9ab95ba57cf7c7920405d9465655dc93f4be | 6adfdc7af84ff84a9a07c4ea254c50fdefbc7d750a83bc3cb05609c824372f71 | 4fcd2dc1fa6a86a9716cb1e25547c2377a922544b051f31ad104b871db74495b | 5421d0086f1817890a5b3797eb24336d2fa62c5742de84137addd3bdca275444 |
| result-descriptor | 2495de3d60f435b875cd916c218f9ab95ba57cf7c7920405d9465655dc93f4be | 6adfdc7af84ff84a9a07c4ea254c50fdefbc7d750a83bc3cb05609c824372f71 | 4fcd2dc1fa6a86a9716cb1e25547c2377a922544b051f31ad104b871db74495b | 5421d0086f1817890a5b3797eb24336d2fa62c5742de84137addd3bdca275444 |
| local-filter | 2495de3d60f435b875cd916c218f9ab95ba57cf7c7920405d9465655dc93f4be | TypeError: filter trap sentinel | 4fcd2dc1fa6a86a9716cb1e25547c2377a922544b051f31ad104b871db74495b | TypeError: filter trap sentinel |
| local-iterator | 2495de3d60f435b875cd916c218f9ab95ba57cf7c7920405d9465655dc93f4be | 6adfdc7af84ff84a9a07c4ea254c50fdefbc7d750a83bc3cb05609c824372f71 | 4fcd2dc1fa6a86a9716cb1e25547c2377a922544b051f31ad104b871db74495b | 5421d0086f1817890a5b3797eb24336d2fa62c5742de84137addd3bdca275444 |

## Provenance and interpretation

- Baseline `web/analysis.mjs:477-524`: `localReport` aliases the live `report`; provider callback at line 522 runs before export. Candidate same logical location; confirm with `git show 7f07e44:web/analysis.mjs | nl -ba` when correlating.
- Baseline `web/analysis.mjs:643-645`: JSON.stringify reads the report and nested array; array indices, `toJSON`, ownKeys and descriptors on proxied cell are observed.
- Baseline `web/analysis.mjs:648-671`: Markdown accesses report fields and invokes `report.cells.filter`; this makes a filter trap a Markdown-only exception.
- Baseline `web/analysis.mjs:522` invokes `sanitizeProviderResult`; the baseline reads direct recognized fields and does **not** invoke `ownKeys`/descriptor on the returned proxy. Candidate `web/analysis.mjs:466-479` adds `Object.keys` and `Object.hasOwn` checks, triggering both traps. **Crucially**, the deliberately sparse `{ summary: 'ok' }` provider value is rejected by candidate validation, but `web/analysis.mjs:525-535` catches that error and falls back to local mode (`semanticProvider=null`, `providerError` set). The candidate hashes therefore characterize fallback reports, not successful semantic-provider exports.
- Candidate export locations: `web/analysis.mjs:657-660` JSON; `662-685` Markdown and its `cells.filter`.
- `Promise` resolution probes `result.get:then` before sanitizer. Both `JSON.stringify` of an array and Markdown `filter` avoid the intercepted `Symbol.iterator`, so this trap is negative evidence, not immunity for arbitrary downstream consumers.

## Limits

The harness instruments five representative traps and a one-cell snapshot; this is not exhaustive proof against stateful, reentrant, revoked, throwing, or non-configurable-target proxies. Cross-SHA hash differences also reflect source changes unrelated to the trap itself; compare case deltas *within* each SHA. Potential follow-ups: throwing descriptor/ownKeys trap during candidate sanitizer, stateful read-count getters, proxy-revocation interleaving.
