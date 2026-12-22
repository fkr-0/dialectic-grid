# Lane 03 — campaign persistence release review (2026-11-20)

## Identity and Git state

- OCP: `DIALECTIC-GRID-03-CAMPAIGN-PERSISTENCE-20261120-642149`.
- Planning and actual baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`; no drift.
- Original main: `main...origin/main [ahead 4]` with unrelated untracked `agent-prompts/`, `bridge.yml`, `docs/reviews/`, `prompts/`; untouched.
- Isolated branch/worktree: `agent/dg-040-campaign-persistence`, `/home/user/.ws-bridge/worktrees/dialectic-grid-campaign-persistence`; initially clean.
- Changed: `tests/campaign_phase21_terminal_e2e.rs`; this report and three files under `docs/release-review/followups/`.
- No schema change, runtime authority expansion, push, tag, deploy or merge.

## Public route and fixture

`tests/campaign_phase21_terminal_e2e.rs::phase21_script()` is the shortest existing complete public fixture reused without duplicating its several hundred movement/learning/campaign commands. It routes by deterministic BFS across passable starter-world cells, visits registry, public-key lab, Harbor, Tidegate, Freehouse and Breakwater, exercises public `contract`, `reason`, `verify`, `civic`, `talk`, `quest`, `answer`, `branch`, and Phase-3–21 commands, with Harbor choice and a final dissent civic-memory/synthesis path. It reaches `act2.relay-civic-synthesis-complete events=33`.

New regression `phase21_cold_save_load_preserves_civic_synthesis_and_rejects_duplicate` runs the full script in a fresh CLI process, replaces terminal `q` with `save <temp-path>`, exits, cold-loads in another process, re-issues the already-committed synthesis command, and checks final objective remains at 33 events. Existing `breakwater_line_terminal_teaches_tidegate_closure_dissent_without_new_authority` proves the typed historical artifacts and no new authority along that route. This does not prove all seven theoretical Phase-20 artifacts reachable; source documentation explicitly marks one nonservice-staging variant unreachable under capacity invariants.

Run: `cargo test --test campaign_phase21_terminal_e2e -- --test-threads=1` → exit 0, 2 passed. First exploratory run exited 101 because a new assertion searched for late fields truncated by the bounded terminal status line; corrected to the observable objective/event-count contract and reran green. This was a test assertion error, not observed campaign mutation.

## Save and recovery model

- `SessionJournal` records bounded parsed line commands (at most 8192 commands, 2 MiB command bytes, 256 bytes/line) and independent provenance edit records; it does **not** serialize an atomic, cross-subsystem whole-state snapshot.
- v2 `DGP1` header binds command count, audit count, identity and observer/player role to a SHA-256 checksum of the payload. The payload has `C\t` command and `A\t` audit records. `ProvenanceLog::verify` and replay-time edit-event validation check provenance-chain and actual edit correspondence. SHA-256 here is an integrity checksum, **not an authenticated adversary-proof signature**.
- v1 uses legacy FNV checksum and has no provenance records. Loading marks migration required; `restore_journal` replays each edit to reconstruct audit records before marking v2-ready. Direct v1-to-v2 `save` without replay is refused.
- Load constructs a fresh `Game`, parses and executes every saved command, validates each replayed edit and audit count, and swaps both game and journal only on total success. Bad checksum/format/command/replay leaves live in-memory state intact; existing `tests/persistence_e2e.rs::corrupted_save_is_rejected_without_replacing_live_session_state` asserts position remains x=6 after corruption.
- Save writes a same-directory temporary sibling, flushes and `sync_all`s its file, then renames it. It does not fsync the containing directory, and uses a PID-named sibling with `create/truncate`. Thus crash durability of directory rename and concurrent same-PID writers are **not proven**.
- Replaying non-mutating/rejected public commands is part of the journal. Determinism assumes unchanged command protocol, starter world and game rules. Externally supplied nondeterministic inputs or upgraded content are not guaranteed a stable whole-state recovery.
- Observer role is checksummed and restored as observer; existing observer load test rejects `build on` mutation. No federation role/capability is granted by these files.

## Gates (isolated branch)

| Command | Exit / observation |
| --- | --- |
| `cargo test --test campaign_phase21_terminal_e2e -- --test-threads=1` | 0; 2/2 |
| `cargo fmt --all -- --check` | initial 1 formatting diff; after `cargo fmt --all`, 0 |
| `cargo check --all-targets` | 0 |
| `cargo clippy --all-targets --all-features -- -D warnings` | 0 |
| `cargo test --all-targets -- --test-threads=1` | 0, all targets passed |
| `node --test tests/web_*.mjs` | 0, 24/24 |
| `git diff --check` | 0 |

## Residual gaps and integration

1. Not a unified snapshot: all-state crash-consistent persistence, concurrent writers, directory fsync and cross-version replay migration are release limitations. A minimal follow-up should establish their intended warranty before altering schemas.
2. The new CLI fixture validates the Harbor/dissent Phase-21 path, not the independent Charter/review route or exhaustive branch permutations. Existing focused campaign phase tests cover atomic rejection and replay of typed events; independent cold-replay parity remains desirable.
3. Terminal status line is bounded and truncates late projection details; comparing every state field requires typed in-process snapshot or richer read-only inspection, coordinated with terminal UX lane. No edits to `src/main.rs` or federation/web.
4. Parent OCP requested three independent ABC follow-ups. Operator preflight `chatgpt-ops status` reported `admission.allowed=false`, health `unhealthy`, memory 88.282% at/above 88% ceiling, 17 working semantic tabs. To honor fail-closed fleet capacity, no forced dispatch. Three uniquely identified, executable prompts preserved under `docs/release-review/followups/` for capacity-safe scheduling. Do not infer any child completion from these files.

## Intended merge order

After independent review, integrate this test/report branch after any overlapping campaign source changes (none observed on the planning baseline), before release-engineering final gate. Rebase/retest if main advances; no direct merge performed.
