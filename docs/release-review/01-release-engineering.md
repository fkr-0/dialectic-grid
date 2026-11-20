# Lane 01 — release engineering review

OCP: `DIALECTIC-GRID-01-RELEASE-ENGINEERING-20261120-E21D8B`
Branch: `agent/dg-040-release-engineering`
Date: 2026-11-20

## Git evidence

- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a` (local main, no observed drift).
- Initial isolated worktree: clean, detached HEAD at baseline. Original checkout reported dirty; its untracked `bridge.yml` was not touched.
- Final branch commit: see Git log after guarded commit; no merge, push, tag or deployment performed.
- Scope: manifest, release/CI/Pages workflows, changelog, MIT license, this review and three follow-up prompt documents only.

## Defects and contract decisions

1. The original crate omitted documentation, homepage and repository metadata; `cargo package --locked --allow-dirty --list` emitted a warning. Fields now point to the verified `git@github.com:fkr-0/dialectic-grid.git` origin (HTTPS form), with README declared as readme.
2. A standalone conventional MIT license file was absent from package inventory. `LICENSE` is now included. Preserve SPDX `license = "MIT"`; do **not** also set `license-file`, because Cargo warns those fields are redundant for a standard SPDX license.
3. CI, Pages and tag-release verification previously ran only `tests/web_core.mjs`; all now execute shell-expanded `node --test tests/web_*.mjs`, admitting independently named future suites. Node 22 on all three workflows; no additional package manager required.
4. Do **not** bump `0.4.0-rc.1` to stable until integrator has merged and qualified all eight lanes. Existing tag check requires the exact `v${Cargo version}` string on tag pushes. `workflow_dispatch` verifies/builds/upload artifacts but does not publish a GitHub release.
5. Static web production artifact is exactly `web/`, with `index.html`, `app.mjs`, `core.mjs`, `analysis.mjs`, `multiplayer.mjs`, `styles.css`. Pages pushes to `main` deploy after verification; tag release does not itself deploy Pages.
6. Platform build matrix: Linux x86_64 GNU, Windows x86_64 MSVC, macOS aarch64 and x86_64. Unix tar.gz and Windows zip plus SHA256 companion; resulting GitHub Release publication on tag is not locally observed.

## Executed release gates (isolated worktree, 2026-11-20)

| Command | Exit | Evidence |
| --- | ---: | --- |
| `cargo fmt --all -- --check` | 0 | no diff |
| `cargo check --locked --all-targets` | 0 | all targets compiled |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | 0 | no lint errors |
| `cargo test --locked --all-targets -- --test-threads=1` | 0 | complete Rust suite succeeded |
| `node --test tests/web_*.mjs` | 0 | 24/24 passed |
| `cargo package --locked --allow-dirty --list` | 0 | license and web assets present; no missing-field warning after edit |
| `cargo package --locked --allow-dirty` | 0 | packaged 112 files / 2.7 MiB; package verifier compiled |
| `git diff --check` | pending final check | verify after final edits |

The `--allow-dirty` exception is necessary in an uncommitted branch and must not substitute for the actual clean-tree final gate. Initial concurrent Cargo processes waited on build locks. Earlier transient warning regarding simultaneous `license` and `license-file` was corrected before handoff.

## Final 0.4.0 promotion checklist (integrator-owned)

- [ ] Merge all eight reviewed lanes in agreed dependency order. Merge this metadata/gate lane after final web test additions, or re-run web globs on final integration HEAD.
- [ ] Review versioned API/data compatibility: `web-v1` read compatibility, `web-v2` provenance replay, Rust local save v1→v2, DGF1/DGS1/DGC1 federation assumptions. Follow the specialist lane evidence; release engineering does not establish federation compatibility.
- [ ] Confirm README, `docs/MULTIPLAYER.md`, screenshots/examples and changelog match integration HEAD. Document optional network dependencies (PeerJS/WebSocket) distinctly from dependency-free offline static web.
- [ ] Change crate version to `0.4.0` and update Cargo.lock, README and changelog in a single reviewed promotion commit; replace RC date/notes with the real release date. Do not claim this has happened.
- [ ] Run `cargo fmt --all -- --check`, `cargo check --locked --all-targets`, `cargo clippy --locked --all-targets --all-features -- -D warnings`, `cargo test --locked --all-targets -- --test-threads=1`, `node --test tests/web_*.mjs`, static asset sanity, `cargo package --locked --list`, and `cargo package --locked` on a clean final HEAD.
- [ ] Verify archive inventory, MIT license, SHA256 assets, platform binaries through actual GitHub CI and downloaded artifacts. Check Windows and both macOS builds; local Linux tests do not cover those targets.
- [ ] Only after CI success, create annotated `v0.4.0` tag pointing at the exact qualified commit; authorized operator then pushes tag. Tag push triggers binary release, while main push separately triggers Pages.
- [ ] Test installation/launch from downloaded per-platform artifact and static-host smoke tests. Record deployment URL and run IDs only after observed success.

## Rollback

Do not delete assets or force-push. For a failed tag workflow, stop promotion and retain the failed run/artifact evidence; correct on a new reviewed commit and new version/tag as appropriate to published semantics. For a Pages regression, revert the offending main commit with a normal revert PR and require Pages verification before merge. Restore stable static web by redeploying the last known good main revision, under explicit deploy authorization.

## Known risks / integration seams

- GitHub-hosted CI, Pages, release publication, cross-OS runners and browser end-to-end tests were **not executed here**. Workflow YAML is inspected, not validated by an actual Actions run.
- `cargo package --locked --allow-dirty` succeeds, but final `cargo package --locked` requires a clean commit.
- A separate web lane may add suites after this branch: shell glob picks them up automatically; test file naming must retain `tests/web_*.mjs`.
- `README.md` and runtime source were deliberately not edited. Integrator must align current RC description with new analysis/multiplayer functionality and eventual stable notes; README's current release wording is not stable-ready.
- Review-only follow-ups: `prompts/dg-040-followup-package-audit.md`, `prompts/dg-040-followup-platform-matrix.md`, `prompts/dg-040-followup-web-asset.md`. Their independent receipts require inspection; dispatch is not completion.
- Canonical operator observation (`chatgpt-ops ps --project dialectic-grid`): all three follow-ups were actually sent and are `working`: package audit `5679d`, platform matrix `e6077`, web asset seam `c8357`. Initial batch command timed out after reporting two send receipts, but the independent queue observation confirmed all three. No worker completion is claimed.
- Preferred merge order: feature/test lanes first, then Lane 01 CI/metadata adaptation, then integrator-only stable version and tag.

## Suggested stable release notes (draft, subject to lane validation)

0.4.0 brings elastic browser grids with non-destructive resizing and replay-verifiable provenance, readable Markdown export, an optional collaborative multiplayer layer, and argument/evidence analysis in the browser. The Rust terminal game remains a deterministic local realm with established semantic federation and save formats. Breaking compatibility must be assessed by specialist reviews before calling this stable.
