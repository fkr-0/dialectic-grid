# DG07-DESC-TOJSON-20261121-A — host-only falsification

## Identity and limits

- Parent: DIALECTIC-GRID-20261121-01-DESCRIPTOR-GETTER-4D20D5-20261121-6FC4D1
- OCP: DIALECTIC-GRID-DG07-DESC-TOJSON-20261121-A-20261121-4C881B
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a` (`web/analysis.mjs` SHA256 `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`)
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` (`web/analysis.mjs` SHA256 `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`)
- Execution: isolated detached worktree; no browser/network/hardware/source mutations.
- Test: `node tests/dg07_desc_tojson_fu.mjs`. Six passing deterministic cases *per SHA*, original source imported from `git show <SHA>:web/analysis.mjs`; fixed 2026-11-21 UTC clock.
- Exact provenance baseline: `web/analysis.mjs:522` passes live `report` as `localReport`; `:643-645` validates schema then calls `JSON.stringify(report,null,2)`; `:648` Markdown converter, `:671` iterates unchanged report cells. Candidate respective lines `:528`, `:657-659`, `:662`, `:685`. Candidate catches only errors *during provider.analyze*, before the subsequent export.

## Byte-exact outputs

All 12 tests passed. JSON and Markdown output hashes below are SHA256 over exact output UTF-8 bytes including terminal newline. Each column is **identical on baseline and candidate** for a given case.

| Poison applied to `report.cells[0]` | JSON serialization | JSON SHA256 | Markdown SHA256 |
|---|---|---|---|
| Own `toJSON() { return 17 }` | `cells:[17]` | `cfcb65cfc879aa4c80028d60bf42e0609662546b9f87de83299bee06470988fe` | `8c5ccb804901288c9140f3e389d0d3c7c26fbf3dce50619d451752d7c04edb79` |
| Own throwing `toJSON` | Error `TOJSON_SENTINEL`; **no JSON bytes** | n/a | same |
| Getter returns `toJSON` function | `cells:[{"poisoned":true}]` | `b8a6942acb0520b001a6a6176310bf89df15dcb1f19e0403f3bb1fbbd0f23a3e` | same |
| Inherited `toJSON` on prototype | `cells:[{"inherited":true}]` | `7b5131bcb6ba9c70f93de499a14f206b3b7b4c907e4ecac54f9e5a5fcccba5c0` | same |
| Own `toJSON() { return undefined }` | `cells:[null]` | `f1622109f446eac4deff940406b649a3694d69774a769693f74ac3bec7917622` | same |
| Own `toJSON() { return "REPLACED" }` | `cells:["REPLACED"]` | `3d193bfbc441b4ecb0f04aa21e2ea14d95c56b7c34e7b39e8f5b60f6a3fd2b04` | same |

## Exact field loss and divergence

The original cell has these ten top-level keys in order:
`index, coordinate, populated, layers, structure, fallacies, evidence, strength, counterarguments, strengtheningSuggestions`.

All ten fields are absent from the serialized cell in *every non-throwing poisoned JSON variant*, although the in-memory object remains intact. The `undefined` return is converted to `null` because the poisoned object is an array element. The throwing case yields no JSON and hence no serialized field set.

Markdown retains the unpoisoned cell text `The policy should change because measurement is available.` in all cases and yields a single identical hash across all six scenarios *and both SHAs*. This proves a serialization-specific divergence, not mutation of the original cell's own text/structure fields. The candidate's provider catch does not stop post-provider JSON serialization poisoning.

## Uncertainty and next seams

This demonstrates a deterministic *in-process provider callback* that mutates the report object passed as `localReport`. It does not establish reachability by a remote JSON-only provider, nor prove exploitation across a browser postMessage/JSON boundary. No actual download UI, inherited pollution outside the cell, or root-array `toJSON` behavior was run in this owned test. Other workers should independently test these seams.

## Fleet follow-up handoff

Three distinct executable prompts preserved in `agent-prompts/01-root-array-dg07-desc-tojson.md`, `agent-prompts/02-escape-sinks-dg07-desc-tojson.md`, and `agent-prompts/03-cross-format-dg07-desc-tojson.md`. The operator status observed at 2026-11-21 18:28 UTC reported `admission.allowed=false`, `reason=resource health policy blocks admission`, memory 95.24% above 95% ceiling, five windows each with 16 tabs/leased. **Not dispatched**: permission/physical-capacity fail-closed; no worker receipt should be inferred.
