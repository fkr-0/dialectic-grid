# DG07 export download lifecycle C2

- Canonical task: `DIALECTIC-GRID-DG07-EXPORT-FAILURE-DOWNLOAD-20261121-C2-20261121-AEEFEE`
- Scope: HOST ONLY; isolated detached worktree; no source/main edits, browser, npm, network, GPU, hardware, CI, deployment or cleanup.
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e44`
- Source: `web/app.mjs`, SHA-256 for **both** pins `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`.
- Test: `node --test tests/07-export-download-lifecycle-c2.mjs` => 18 passed, 0 failed.
- Test source SHA-256: `14f3d489765cace4c1ee9e76a50aaf405d9839f08f1f4ef00ff7ff0748688c1c`.

## Method

Production function bodies are extracted verbatim into an isolated Node VM with deterministic Blob, URL, DOM anchor and timer stubs. Separate JSON and Markdown invocations run one success plus each of eight fault injections. The tests examine synchronous exceptions and late cleanup, retained DOM anchors, retained object URLs, previous download entries, status calls and the original report object. This is a host-model result, **not** proof of browser download persistence or browser-specific exception dispatch.

## Evidence matrix

| Fault | Status immediately after attempt | DOM link remains | Object URL remains | Prior artifact | Report sink |
| --- | --- | --- | --- | --- | --- |
| no fault | good; timer later revokes | no | until timer, then no | preserved | unchanged |
| Blob construction | none; uncaught sync error | no | no | preserved | unchanged |
| createObjectURL | none; uncaught sync error | no | no | preserved | unchanged |
| createElement | none; uncaught sync error | no | **yes** | preserved | unchanged |
| append | none; uncaught sync error | no | **yes** | preserved | unchanged |
| click | none; uncaught sync error | **yes** | **yes** | preserved | unchanged |
| remove | none; uncaught sync error | **yes** | **yes** | preserved; new click recorded | unchanged |
| setTimeout | none; uncaught sync error | no | **yes** | preserved; new click recorded | unchanged |
| revokeObjectURL (timer callback) | good before late uncaught error | no | **yes** | preserved; new click recorded | unchanged |

All rows verified independently for both formats. When a download click is recorded, the stub does not prove that an operating system or browser completed a file transfer. Even an apparently successful click can produce no user-visible downloaded file.

## Assessment

Both pins share the same unguarded `download` sequence; there is no `try/finally` for anchor removal or URL revocation, and the export handlers do not catch failures. Error boundaries are **not** transactionally atomic: click may have fired even when a later cleanup step throws, and the success status may be absent. When revocation throws in the queued callback, the earlier success status survives. No report-sink mutation is observed from these two production entry points.

Potential remediation belongs to the parent/integration owner: guarded synchronous cleanup, revocation scheduling fallback, and an explicit definition of what a successful export status guarantees. Do not conflate a successful click with durable file survival.

## Boundaries and follow-up

No changes were made to `web/app.mjs`; test code and this review only. Separate follow-up investigations cover timer queue isolation, exotic DOM property/accessor faults, and status/download semantics, with no overlapping source edits.
