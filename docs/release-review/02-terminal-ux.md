# Lane 02 — terminal UX release review

## Scope and Git state

- Task: `DIALECTIC-GRID-02-TERMINAL-UX-20261120-CD5DEF`.
- Pre-state: `main` at `25b4265de3afcd0847f22a4fe389b73e6662857a`, four commits ahead of `origin/main`; untracked `bridge.yml`, `agent-prompts/`, `docs/reviews/`, and `prompts/` untouched.
- Isolated worktree: `agent/dg-040-terminal-ux` created at `25b4265`; no modification to shared `main`.
- Owned modifications: `src/main.rs` and `tests/tty_movement_e2e.rs`. Review evidence and three read-only follow-up prompts are under `docs/release-review/`.

## Contract decisions and observed behavior

- Interactive TTY uses Crossterm raw mode protected by a `Drop` guard; there is no alternate-screen enter/leave sequence. Normal `q`, `:q`, and in-band Ctrl-C return through the guard and restore ECHO/ICANON, verified on a Linux PTY. An external terminating signal and forced process termination are **not** covered by this guard; signal-safe restoration needs a separate design and is not claimed here.
- `?` keeps the historical `KEYS [both]` prefix for campaign PTY compatibility and displays `:save :load` within an 80-column status footer. `:` remains required; `--line` command parsing is untouched.
- The interactive bottom line says `OBSERVE` for the read-only role and `PLAY` for the player, irrespective of ANSI color.
- Terminal matrix (Linux PTY, `NO_COLOR=1`): 1 row × 10 columns has only one prompt row and no out-of-range second-row cursor sequence; 23 and 24 rows × 80 columns show the prompt on the last row, help without early movement, and restore ECHO/ICANON. Narrow columns necessarily clip status/help; they do not guarantee full discovery text.
- SIGPIPE on an already closed stdout pipe in `--demo` exits with SIGPIPE and no panic text. Plain/`NO_COLOR` renderer omits styling; interactive terminal control sequences for cursor positioning/clear are still necessary and are not equivalent to a byte stream free of all ANSI control sequences.

## Verification log

- Initial `cargo test --test tty_movement_e2e -- --test-threads=1`: **exit 101**, 16 passed / 2 failed because the new help message was clipped at 80 columns; corrected.
- Second run: **exit 101**, 18 passed / 1 failed because existing PTY harness waited exclusively for `PLAY`; corrected for observer role.
- `cargo fmt --all -- --check`: **exit 0**.
- `cargo check --all-targets`: **exit 0**.
- `cargo clippy --all-targets --all-features -- -D warnings`: **exit 0** (before final help prefix adjustment; rerun for final qualification).
- First `cargo test --all-targets -- --test-threads=1`: **exit 101**; existing `campaign_tty_e2e` asserted `KEYS [both]`, temporarily broken by help wording. Historical prefix restored.
- `cargo test --test tty_movement_e2e --test campaign_tty_e2e -- --test-threads=1`: **exit 0**, 19 + 2 passed.
- `node --test tests/web_*.mjs`: **exit 0**, 24 passed.
- Final `cargo fmt --all -- --check`: **exit 0**; final `cargo clippy --all-targets --all-features -- -D warnings`: **exit 0**.
- Final `cargo test --all-targets -- --test-threads=1`: **exit 0**, all targets passed (output was truncated by the command-output cap; terminal exit status verified).

## Independent follow-ups (canonical ChatGPT ABC operator)

- `643b5` — PTY signal/EOF verifier, OCP `DIALECTIC-GRID-FOLLOWUP-PTY-SIGNAL-20261120-B18F91`: dispatched, observed `running`.
- `d403e` — tiny-terminal/resize verifier, OCP `DIALECTIC-GRID-FOLLOWUP-TINY-MATRIX-20261120-020F8D`: dispatched, observed `running`.
- `7c64a` — line/pipeline verifier, OCP `DIALECTIC-GRID-FOLLOWUP-LINE-PIPE-20261120-4F2AAF`: dispatched, observed `running`.
- Each has a branch-local, self-contained prompt file. These are verification tasks, not source-edit authority; dispatch is not evidence of completion.

## Residual risk and integration

- External SIGTERM/SIGHUP, PTY hangup, resize behavior, and truly tiny widths need independent falsification; see the three scoped read-only follow-up prompts.
- No persistence/federation/world ownership changed. The UX is a compatibility patch suitable for merging after lane 02 review and before release engineering final qualification. Do not merge this branch until the final broad gate and independent signal findings have been considered.
- Linux PTY assertions do not establish macOS/Windows portability. Windows is excluded by the Unix-only test module.
