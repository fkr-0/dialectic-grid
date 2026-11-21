# DG07 recovery bootstrap provenance shapes — falsification

- OCP: `DIALECTIC-GRID-DG07-RECOVERY-BOOTSTRAP-PROVENANCE-SHAPES-202611-20261121-39D845`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Host-only isolated worktree: `/home/user/.ws-bridge/worktrees/dg07-provenance-shapes-39d845`.
- No browser, npm, devices, pushes or source edits.

## Findings

Recovery rejects every **tested hostile, syntactically valid** JSON document and does not invoke `localStorage.setItem` or `removeItem`. The bootstrap catch falls back to a fresh `Release Review` grid with an error status. Intact stored recovery is restored with `good` status, index zero and no writes. These claims are specific to the 13 cases executed and the source-derived harness; they do not prove that all JSON input is safe.

| Class | Test and result |
| --- | --- |
| Valid stored proof | Restores state, no writes |
| Duplicate sequence | Rejected |
| String sequence | Rejected |
| Nonarray provenance | Rejected |
| Null audit record | Rejected |
| Own enumerable `__proto__` field | Rejected |
| Own enumerable `constructor` field | Rejected |
| Nested change mutation | Rejected by hash |
| String `"NaN"` revision | Rejected |
| JSON `1e309` dimension yielding Infinity | Rejected |
| Grid state/replay mismatch | Rejected |
| Chain-tip mismatch | Rejected |
| Invalid array-shaped nested change | Rejected |

The first prototype test fixture accidentally used assignment to `__proto__`, changing the object's prototype without creating an enumerable own property. That test initially failed because the supposedly hostile field was not serialized. The fixture was corrected using `Object.defineProperty(..., { enumerable: true })`; the corrected test passes. This is a harness construction pitfall, not a source vulnerability.

## Source provenance

Identical relevant bytes in both pinned commits (checked with `sha256sum` and `git show <sha>:<file> | sha256sum`):

| Source | SHA-256 for both commits | Key lines |
| --- | --- | --- |
| `web/app.mjs` | `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4` | 769–791 |
| `web/core.mjs` | `aed52097088807db32a573003df0bc26e057a8caef068c64059b5efbe567d313` | 88–95, 102–113, 148–163, 197–205, 313–349 |

- `web/app.mjs:777–787`: storage read, `JSON.parse`, import and rejection message; `789–791`: fallback creation/render. No storage writer is called in this source range.
- `web/core.mjs:105–113`: provenance requires an array and exact record fields.
- `web/core.mjs:148–163`: sequence, metadata, predecessor, SHA-256 validation.
- `web/core.mjs:197–205`: grid shape, chain-tip, and immutable replay equality gates.
- `web/core.mjs:313–349`: dimension/revision/cell validation and replay state/transition checks.

## Reproduction

From the isolated worktree:

```sh
node --test tests/07-recovery-bootstrap-provenance-shapes.mjs
```

Observed stdout summary:

```text
ℹ tests 13
ℹ suites 0
ℹ pass 13
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
```

The test imports **real** `GridWorkspace` from `web/core.mjs` and extracts the actual `bootstrap()` source from `web/app.mjs`, injecting minimal UI/storage stubs into an async function. Its 13 test names and individual PASS lines are emitted by the executable. This is stronger than a hand-transcribed bootstrap but weaker than browser execution: event registration, `render()` internals, other startup side effects, persistence on later user actions, storage quotas, simultaneous tabs and the asynchronous analysis report sink are **outside scope**. No browser or storage state was modified. A second runtime execution in the candidate worktree was not necessary for these two source files because their content hashes are identical, but that does not imply whole-application parity.

## Parent artifact caveat

The requested parent-owned paths `docs/release-review/07-history-recovery-b-corrupt-bootstrap.md` and `tests/07-history-recovery-b-corrupt-bootstrap.mjs` were absent in the inspected main worktree and neither exists in baseline commit `25b4265`. They were not edited. Therefore cross-checking the parent's eventual runtime oracle was not possible at the time of this test.

## Follow-up boundaries

Any follow-up must avoid duplicating existing legacy-schema, import-epoch, descriptor, or export-conversion tasks, and must verify genuinely independent behavior. No source fix is proposed on the evidence above.

### Canonical operator follow-up admission (2026-11-21)

Three self-contained prompts were authored under `prompts/20261121-07-recovery-shapes-fu-*.md` and admitted with `chatgpt-ops run ... --project dialectic-grid --hold`:

| Prompt | Operator ref | Observed state |
| --- | --- | --- |
| `07-recovery-shapes-fu-proto-nested-39d845` | `ad573` | held draft |
| `07-recovery-shapes-fu-storage-atomic-39d845` | `cd3d5` | held draft |
| `07-recovery-shapes-fu-rehash-39d845` | `c3f5f` | held draft |

The operator's `chatgpt-ops status` returned `admission.allowed: false`, `reason: generation target reached`, five windows at 16 tabs each (80/80), and 44 semantically generating tabs. Consequently **none of these three is claimed dispatched or running**. Exact future delivery commands after capacity clears: `chatgpt-ops go ad573`, `chatgpt-ops go cd3d5`, `chatgpt-ops go c3f5f`; first recheck `chatgpt-ops ps` and avoid duplicate sends. This is a fleet-capacity blocker only, not a code-verification failure.
