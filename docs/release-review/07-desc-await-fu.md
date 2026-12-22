# DG07 descriptor mutation across awaits — host-only evidence

Task: `DIALECTIC-GRID-DG07-DESC-AWAIT-20261121-B-20261121-57DACA`.

## Reproduce

Run `node --test tests/dg07_desc_await_fu.mjs` from the isolated checkout. Result: **12/12 pass** (six cases on each SHA). The test loads `git show <ref>:web/analysis.mjs` as a data-URL ES module; source is never edited. Machine-readable JSON lines on stdout contain per-case hashes, descriptor snapshots, identity flags and failure results. No clock, browser, HTTP, GPU, device, or endpoint needed.

Git sources: baseline `25b4265de3afcd0847f22a4fe389b73e6662857a` / `web/analysis.mjs` SHA-256 `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`; candidate `7f07e44` / `web/analysis.mjs` SHA-256 `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`.

## Source provenance

- Baseline `web/analysis.mjs:477-524`, specifically `:481-518` creates `report`, `:522` passes the **same object** as `localReport` across an awaited provider call, and `:524` returns it. Candidate has the equivalent construction at `:482-523`, `:528` passes the same object, and `:535-536` returns it after a catch which annotates `providerError` / sets engine mode to local on rejected provider work (`:529-534`).
- Both versions: `web/analysis.mjs:643-646` (baseline; candidate analogous lines) serializes with `JSON.stringify`, invoking enumerable getter descriptors; `analysisReportToMarkdown` explicitly reads `report.summary` even when nonenumerable.
- `web/app.mjs:439-456` awaits `analyzeGrid`, catches analysis failures; `:459-468` invokes exports without surrounding try/catch, outside the provider failure-capture boundary.

## Hashes (SHA-256 of exact emitted UTF-8 exports)

For the first five successful-provider cases the hashes are **identical across both source SHAs**. A dash means export throws before bytes exist.

| Case | JSON sha256 | Markdown sha256 |
|---|---|---|
| sync-getter | `8fd8cde00b47e4a5d133ee088a4870c8631e67353cbdc9aca45cf40f6f770157` | `ca212ed5160f424d82235154833c0650c9c08eacff32b414caa6fdbfb5d9776e` |
| await-getter | `940bdc57a6aa96f69bf9e11135960a18456666d5cd4c75ced3793b1d253f57e1` | `36eb30176fa881deccaa22fbf11ef145a8a000ed4c3e3edbbac27354724e5314` |
| throwing-getter | — `Error: injected getter` | — `Error: injected getter` |
| deleted-summary | `4c4fb69d8fef88fcd894cd9c4783ad7d864efd7514e31e5af78342a63716f3cd` | `fb48ceb6b7cd03e813b7a5b657762133887939ae796a64b1e724bd89906beaae` |
| nonenumerable-summary | `4c4fb69d8fef88fcd894cd9c4783ad7d864efd7514e31e5af78342a63716f3cd` | `9b68612bd739fa0de9e12ac47d2e8ddee0f05c66c1ed0bcf1db8a5f244f00b23` |
| provider-throws baseline | — analysis rejects `Error: injected provider rejection` | — analysis rejects |
| provider-throws candidate | `048fc4eed4dbff304dc69e9c9b1f2018fc0f452e7d8a48f1854a49c06c6fe315` | `608595ccb1b559de9b7820bcd3d89d8505a5a49eb623ec07df5db89ad32b613d` |

## Conclusions and limitations

All 12 cases retain `captured === localReport` before and after awaited microtasks. A getter installed after the first microtask is live on the final returned report; there is no defensive copy. A throwing summary getter does **not** fail `analyzeGrid`; both export functions fail later. Deletion omits JSON summary but emits an `undefined` line via Markdown's join. Nonenumerable summary is omitted from JSON but still used by Markdown. Candidate catches provider rejection and returns local fallback; baseline propagates it. These are host-only direct API demonstrations, not claims about real network providers, UI download completion, or access via the built-in HTTP provider implementation.

Further independent seams: receiver/`this` getter side effects; field-level nested descriptor poison; UI export failure capture. They require separate ownership and independent assertions, without modifying application source.
