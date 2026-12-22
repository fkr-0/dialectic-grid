# Dialectic Grid

Federated 2D knowledge/governance playground with a Rust terminal application and a dependency-free static browser grid.

The current 0.4.0-rc.1 release candidate keeps gameplay/world semantics dependency-light, with `crossterm` used only for safe interactive terminal input/lifecycle and `sha2` used for release-grade provenance integrity. It now has a real **144x20 connected realm composed of three typed 48x20 districts**, rendered through a terminal-sized world viewport rather than a text-menu mock. Players move between Cypher Yard, Archive Annex, and Signal Vault, switch into builder mode, edit terrain, collide with those edits immediately, and produce compact semantic world deltas on stable global coordinates.

The visual language is original: Cypher Yard, neon grid floors, ink walls, archive booths, breakbeat/cypher status language, and a limited ANSI palette evoke a 1990s boom-bap/graffiti atmosphere without copying lyrics, logos, album art, or artist-specific visual work.

## Run it

The browser app is live at <https://fkr-0.github.io/dialectic-grid/>.

```bash
cargo run
cargo run -- --version
```

### Browser app

The browser target is a static application: there is no bundler, server runtime, or package-manager dependency in the production artifact. Serve the `web/` directory from any static host:

```bash
python3 -m http.server 4173 --bind 127.0.0.1 --directory web
# open http://127.0.0.1:4173/
```

It provides bounded grid creation and non-destructive resizing up to 24×24, direct thesis / antithesis / synthesis cell editing, verified browser-local recovery, JSON import/export, readable Markdown export, and a SHA-256 predecessor-chained audit trail. Every accepted browser mutation records an ISO-8601 timestamp, author, change description, revision transition, predecessor hash, and record hash; resize records additionally bind the before/after dimensions. Import and local recovery first verify the hash chain and then replay it from grid creation, so state that diverges from provenance is rejected. Browser schema `web-v2` remains read-compatible with valid `web-v1` documents from 0.3.x.

Production web deployment is exactly the contents of `web/`. `.github/workflows/pages.yml` verifies the browser core and uploads that directory to GitHub Pages without a build transform.

Browser multiplayer is now layered over the same verified `GridWorkspace` model. The lobby can host or join a room over optional PeerJS P2P or a configurable WebSocket relay, with participant/spectator roles, live editing presence, deterministic field-level conflict handling, and an optional turn-based thesis → antithesis → synthesis sequence. Multiplayer operations are replayed in a deterministic total order into the normal append-only provenance chain; simultaneous same-field edits therefore remain auditable instead of disappearing silently. Grid topology/import is locked while connected and the final synchronized grid remains local after leaving. See [docs/MULTIPLAYER.md](docs/MULTIPLAYER.md) for relay frames, PeerJS behavior, conflict semantics, and the trust boundary.

When both stdin and stdout are real TTYs, `cargo run` starts directly in immediate-play mode. Movement is single-key and needs no Enter: the default `both` profile accepts both `W/A/S/D` and Vim-style `H/J/K/L` aliases. Every accepted direction becomes the existing `Command::Move(dx,dy)` and the frame is redrawn from authoritative `Game` state; the renderer is never movement authority.

Interactive controls are intentionally small: `?` shows the active movement bindings, `q` quits, and `:` opens command entry for the existing command language. In command entry, type a normal command and press Enter, or press Escape to cancel and return to immediate movement. For example, interactive builder entry is `:build on` + Enter, while `:look` redraws through the existing public parser.

Non-TTY stdin keeps the established line-oriented command protocol, and `--line` forces that mode even on a TTY. This preserves shell/script automation while making the normal terminal launch game-like.

Movement configuration is bounded and fail-closed:

```text
--keys both|wasd|hjkl               select a built-in profile (default: both)
--bind up=ik                        replace all keys for one direction
--bind left=ah --bind down=sj       repeat once per direction as needed
DIALECTIC_GRID_KEYS=hjkl            environment profile
DIALECTIC_GRID_BINDINGS=up=ik,left=ah,down=sj,right=dl
```

Precedence is deterministic. Start with `both`; an environment profile selects the base, then environment direction overrides apply. If `--keys` is present it explicitly resets that environment key configuration to the chosen built-in profile; CLI `--bind` overrides then apply last. Without CLI `--keys`, CLI `--bind` overlays the environment result. A direction override replaces that direction's complete alias set. Custom keys are ASCII alphanumeric only; `q` and punctuation/control keys used by terminal UX are reserved, and duplicate, cross-direction, repeated-direction, empty, or otherwise ambiguous mappings are rejected instead of guessed.

CLI structure is validated before `--help` / `--version` short-circuiting, so those informational flags do not hide unknown arguments or a value-taking option followed by another flag. Input configuration is validated before execution-mode selection, so malformed `--keys` / `--bind` values and malformed `DIALECTIC_GRID_KEYS` / `DIALECTIC_GRID_BINDINGS` values fail with the same diagnostics in raw TTY, `--line`, piped line, and `--demo` runs rather than being silently ignored. `DIALECTIC_GRID_SIZE` is likewise validated even when CLI `--size` takes precedence. Non-UTF-8 environment values and empty comma-separated binding entries are rejected with named diagnostics. `--demo` and `--line` are mutually exclusive.

Raw terminal lifecycle uses `crossterm` rather than hand-written termios manipulation. Raw mode is held by a scope guard and is disabled on normal quit, handled interrupt, EOF/input/output error propagation, and unwinding exits.

Command entry is bounded to 256 bytes in both raw and line-oriented modes. An oversized command is discarded as a whole (never executed as a truncated prefix), and line mode drains the rest of that input line before accepting the next command. Ctrl-C remains a global handled quit even while `:` command entry is active; Ctrl/Alt-modified movement keys are rejected instead of being interpreted as their underlying letters. Raw-mode prompt/sign-off output is clipped to the requested terminal width, including a 1-row terminal where the renderer yields the sole row to the prompt.

Useful controls (type full commands after `:` in immediate TTY mode):

```text
w / a / s / d                 move in line/command mode; immediate TTY also accepts h/j/k/l
build on | build off          enter/leave builder mode
mat brick                     select material
mat ink-wall
mat neon-grid
put X Y                       place one selected tile
rm X Y                        restore one cell to concrete
line X1 Y1 X2 Y2              deterministic Bresenham line
rect X1 Y1 X2 Y2              rectangle outline
rect X1 Y1 X2 Y2 fill         filled rectangle
fill X Y                      bounded deterministic flood fill
stamp cypher X Y              small two-material construction stamp
stamp nook X Y                study-nook stamp (currently knowledge-locked)
events                        inspect latest semantic delta metadata
rules                         inspect build-rule + governance revisions
pulse                         inspect the deterministic four-phase Grid Pulse
objectives                    inspect the Archive Circuit exploration objective
inventory                     inspect knowledge + local exploration resources
whoami                        inspect session identity, role, position, and access
districts                     inspect typed district ranges and visit state
hazards                       inspect current pulse-gated district pressure + signal integrity
encounters                    inspect this cycle's deterministic roaming contact
tutorial                      contextual next-step hint for the current route state
visit                         inspect/use nearby landmarks, fixtures, cyphers, or roaming contacts
topics                        list current knowledge-topic catalog
focus pubkey                  focus general public-key cryptography
focus rsa                     focus RSA
focus elgamal                 focus ElGamal
curriculum                    inspect the playable public-key core syllabus
mastery                       inspect the canonical cross-domain mastery graph
nearby                        inspect reachable semantic entities and graph locks
use keeper.switchboard        use the stable Switchboard Keeper entity
use console.provenance-relay  use the stable Provenance Relay entity
interactlog                   inspect the bounded semantic interaction audit log
quests                        inspect RSA/ElGamal/synthesis progress
interact                      inspect a nearby deterministic learning node
quest rsa                     start/resume RSA at the Key Exchange Lab
quest elgamal                 start/resume ElGamal at the Key Exchange Lab
quest synthesis               start/resume general public-key synthesis there
answer 55 40 27 confidence=80 submit an answer plus self-reported confidence
review                        inspect deterministic spaced-repetition due cards
progress                      inspect XP/resources/reputation/mastery/confidence
learnlog                      inspect the latest semantic learning delta
proposals                     inspect proposal/tally board
propose max-edit 4            propose a bounded world-rule change
propose public-build off      propose a boolean world-rule change
vote 1 yes                    cast this player's ballot
resolve 1                     tally/apply proposal 1 when quorum is met
look                          redraw
q                             quit
```

### Grid Pulse, Archive Circuit, connected districts, and observer sessions

Exploration now has a deterministic local action clock rather than a wall-clock timer. Every successful player move or accepted build advances one Grid Pulse tick. Eight ticks make one phase and four phases make a 32-tick cycle: `blue-hour -> open-stacks -> prime-cypher -> after-hours`. `pulse` reports the current phase and its Cypher Yard atmosphere. Failed movement/edit attempts do not advance the clock, and observer movement is viewpoint-only and never advances semantic time.

The existing nine knowledge landmarks form the **Archive Circuit**. Crossing a landmark for the first time records one bounded archive fragment; milestones at 3, 6, and 9 sites award local `street-cred`. `visit` exposes zone-specific archive-booth lore without changing the historical bare `interact` contract used by the Key Exchange Lab. At the Breakbeat Commons (`R`), `visit` during `prime-cypher` opens one repeatable cypher-session reward per cycle, yielding a local `cypher-token` plus street-cred. These exploration resources are intentionally separate from authoritative campaign XP, reputation, insight, cipher-parts, and trust-marks so ordinary campaign travel cannot farm or perturb established progression economics.

The world now extends eastward without changing coordinate authority. Cypher Yard occupies global x `0..47`, Archive Annex `48..95`, and Signal Vault `96..143`; each district remains 20 rows high and the renderer follows the player through a bounded 48-cell horizontal viewport. The Annex and Vault use deterministic integer-only terrain generation with guaranteed traversal lanes. Two stable `!` signal caches in the Annex each yield exactly one local signal-shard on first `visit`; spending both shards at the `=` Signal Vault gate unlocks eastward player transit. Repeated cache/gate polling cannot mint extra resources. The `?` Afterimage Terminal indexes lore and can consume one local field-note to restore up to two points of damaged signal integrity. District seams and fixtures are world-owned, while ordinary district terrain remains governed/editable using the same global `Coord` + `governance_revision` provenance as Cypher Yard.

District traversal now reacts to Grid Pulse as gameplay rather than ambience alone. Five stable `^` hazard cells are semantic world overlays: Archive Static carries pressure during `blue-hour` and `after-hours`; Signal Feedback carries pressure during `prime-cypher` and `after-hours`. An active contact drains two points from the bounded 6-point signal-integrity meter. If a hit would exhaust integrity, the player deterministically desyncs back to that district's west entrance with integrity restored instead of entering an RNG/death state. Safe movement onto `~` study-mat or `:` neon-grid restores one integrity point, so generated terrain and governed player construction can create safer routes without changing hazard identity. Signal caches restore one point when first claimed and opening the Signal Vault gate fully grounds the meter. `hazards`, `pulse`, `inventory`, contextual tutorial text, warning glyphs, and terminal-bell cues expose the system; observer movement bypasses all hazard mutation along with the rest of local semantic time.

Each district also exposes one roaming `&` contact per Grid Pulse cycle. The contact kind and safe-spine coordinate are generated from only `(district, cycle)` using bounded integer mixing, so every local replay sees the same Cipher Courier, Stack Curator, or Frequency Ghost schedule without storing renderer state or introducing RNG. `encounters` reports the live contact and is observer-safe; a player `visit` within one tile logs that district's contact once for the cycle and yields one field-note, capped at six. Field-notes are local exploration state—not DGF1 authority—and form a closed traversal loop by grounding hazard damage at the Afterimage Terminal. Claimed contacts disappear from the map until the next cycle, and both discovery and grounding emit the existing terminal-bell event cue.

`Game::starter_session(id, SessionRole::Player|Observer)` adds a bounded local identity/access seam. Session IDs are 1..=32 ASCII alphanumeric/`-`/`_` characters and become the local governance electorate identity. Observer sessions can roam the map as a spectator viewpoint, but builder, learning, campaign, interaction, and governance mutation commands fail closed with `OBSERVER LOCK`; observer motion does not discover fragments or advance Grid Pulse. The renderer surfaces role, identity, pulse phase, and fragment progress in the normal Cypher Yard status instrumentation.

For a non-interactive smoke frame:

```bash
cargo run -- --demo
```

You can also script the line protocol:

```bash
printf 'build on\nmat brick\nline 5 12 10 12\nevents\nq\n' | cargo run --quiet
```

### Session persistence and immutable edit provenance

`save [path]` and `load [path]` are host-level commands around the public game command protocol. Save format v2 embeds the deterministic replay journal plus a SHA-256 predecessor chain for every accepted local world edit. Each edit audit record contains the recording timestamp, session author, world/event identity, base and resulting world revision, governance authorization revision, a human-readable change description, predecessor hash, and record hash.

```text
save [path]                  save journal + provenance (default .dialectic-grid.save)
load [path]                  restore and replay-verify journal + provenance
journal                      show replay-command and audited-edit counts
audit                        verify the complete append-only provenance chain
audit export [path]          export verified JSONL; refuses to overwrite an existing file
provenance                   alias for audit
provenance export [path]     alias for audit export
```

Legacy v1 save files remain readable. They are replayed once to reconstruct provenance before a v2 write is allowed; a failed replay, checksum mismatch, audit mismatch, or unexpected extra/missing audit record rejects the load instead of partially replacing live state. The in-game `events` display remains intentionally bounded to the latest 64 edits for operator visibility; it is not the complete persisted audit authority.

## What is real in this phase

- `World` owns a compact flat tile vector using stable `MaterialId` values and explicit integer `Coord`s.
- World edits are bounded semantic operations: set, line, rectangle, flood fill, and named stamps.
- Successful edits emit `EditEvent { event_id, actor, base_revision, revision, operation, changes }` with per-cell before/after deltas.
- Delta replay is strict and deterministic: replicas reject wrong revisions, duplicate cells, out-of-bounds cells, or failed before-state preconditions.
- Solid constructed terrain affects collision immediately. A build that would trap the local player is rejected atomically.
- `WorldRules` carries governable constants (`max_edit_cells`, `max_fill_cells`, `protected_margin`, `public_build`). Zones can be public, protected, or owner-claimed.
- A deterministic governance core is live: proposals snapshot their eligible player electorate and voting rule; duplicate/ineligible votes fail closed; quorum and tie behavior are explicit; accepted results emit replayable revisioned `GovernanceEvent`s and mutate bounded `WorldRules` values.
- The terminal exposes `propose`, `vote`, `resolve`, and `proposals`. The starter local realm has one eligible local player so the loop is playable now; the same core is tested with a three-player electorate and is ready for multiplayer/federation identity wiring.
- Simple majority and supermajority tally mechanisms are separate from world-rule policy, leaving a clean experiment seam for approval/ranked/liquid/quadratic systems without changing the proposal/application boundary.
- Materials can carry knowledge mastery requirements. The starter profile unlocks coding, graffiti, and 1990s-rap materials; the eight requested knowledge domains are represented by starter landmarks and stable domain IDs.
- Public-key cryptography is a ninth first-class knowledge domain. The starter world adds the `K` / **Key Exchange Lab** landmark, and player state can focus `public-key-crypto`, `rsa`, or `elgamal` through `topics` / `focus` commands.
- All nine knowledge landmarks now double as an exploration circuit with first-visit fragment discovery, 3/6/9-site milestones, deterministic local Grid Pulse ambience, and a phase-gated recurring Breakbeat Commons cypher session. This layer is bounded local gameplay state and does not silently become federation consensus or campaign-resource authority.
- Three typed connected districts share one 144x20 global coordinate space. Archive Annex and Signal Vault add deterministic generated terrain, two one-shot signal caches, a shard-spending access gate, a lore/grounding terminal, and five pulse-gated `^` hazard overlays; seam/fixture/hazard cells are protected from edit-based progression bypass while ordinary cells keep the established edit/provenance contract.
- A deterministic roaming encounter deck places one safe-spine `&` contact per district/cycle. Three contact archetypes rotate from integer-derived schedules, claims are once-per-district-cycle, the six-note folio is bounded, and field-notes can be consumed at the Afterimage Terminal for signal-integrity repair. `encounters` is observer-safe while reward claims remain player-only local state.
- Signal integrity is bounded local traversal state (`0..=6`). Active Archive Static / Signal Feedback contacts drain two points, deterministic exhaustion reroutes to the current district entrance, and safe `~` study-mat / `:` neon-grid movement restores one point. The mechanic uses action-sequence Grid Pulse only—no wall clock, RNG, hidden retry state, or federation authority.
- Local sessions have explicit `player` versus read-only `observer` roles plus validated session identity. Observer movement is presentation/viewpoint state only; mutation attempts fail closed before world, learning, campaign, interaction, or governance authority runs.
- Challenge activation is spatial: `quest rsa`, `quest elgamal`, and `quest synthesis` fail closed unless the player is on or immediately adjacent to the Key Exchange Lab. `interact` reports the nearby node deck, so the learning loop is anchored to world coordinates rather than being globally callable menu state.
- The Key Exchange Lab curriculum is playable rather than metadata-only. `quest rsa` and `quest elgamal` each drive four deterministic stages with safe toy-sized arithmetic plus conceptual failure analysis. The RSA route covers modular arithmetic, primes/inverses/exponentiation, public/private roles, encryption versus signatures, padding/OAEP as a critical real-world concept, and why textbook RSA is unsafe. The ElGamal route covers a tiny discrete-log group, probabilistic encryption, fresh ephemeral randomness, nonce-reuse hazards, authenticated exchange, hybrid encryption, and the distinction between ephemeral-session forward secrecy and long-term public-key encryption.
- `quest synthesis` is a third four-stage general public-key node. It reinforces signatures versus fingerprints, key distribution and trust, authenticated exchange versus mere encryption, forward-secrecy boundaries, and hybrid asymmetric/symmetric system design without exposing attack tooling.
- The canonical cross-domain mastery graph is bounded and deterministic: exactly 7 nodes / 5 prerequisite edges. Three starter-domain evidence nodes (coding reproducible builds, urban provenance mark, rap context/citation) combine with two Public-Key Synthesis learning nodes to unlock two synthesis nodes: verifiable publication and contextual trust.
- Exactly two semantic world entities consume that mastery without changing renderer geometry: `keeper.switchboard` at `(35,16)` and `console.provenance-relay` at `(18,10)`. The keeper authorizes verifiable publication; the relay transitions dormant -> prepared -> attested, completes contextual trust, and consumes exactly one earned trust-mark on attestation. `nearby`, `use <entity-id>`, `mastery`, and `interactlog` expose these semantics through the public terminal command path.
- Answers receive deterministic partial credit where appropriate. `confidence=N` records self-reported confidence separately from correctness; improved attempts advance integer mastery, XP, insight, and cipher-parts without letting repeated identical low-scoring answers farm rewards. Clearing a route awards reputation and a `trust-mark`.
- Learning state emits compact `LearningEvent` semantic deltas containing quest/stage, score, confidence, mastery before/after, and reward deltas. DGF1 federation replicates these integers/identifiers directly; terminal frames are never the authoritative learning state.
- Every accepted `LearningEvent` also feeds a bounded deterministic `ReviewSchedule` keyed by `(quest, stage)`. The scheduler uses only integer score/confidence/mastery plus the monotonic learning-event cursor, caps intervals at 32 events and cards at 12, rejects duplicate/out-of-order replay, and can be rebuilt exactly from the semantic learning log. `review` presents due/next cards; wall-clock time and terminal frames are not scheduling authority.
- Crypto progression changes the world. Reaching public-key mastery level 1 unlocks stable material id `cipher-glass`; clearing a crypto route awards the consumable `trust-mark` needed for the `trust-sigil` stamp. That stamp combines crypto `cipher-glass` with graffiti `ink-wall`, while the RSA synthesis stage explicitly joins coding, graffiti provenance, signatures, fingerprints, trust, and hybrid encryption.
- All arithmetic instances are intentionally tiny educational puzzles. Dialectic Grid does not implement production cryptography, password cracking, key theft, interception, malware, exploit automation, or tools for attacking external systems.

A world `EditEvent` retains its local `(node, sequence)` semantic ID, while federation wraps every semantic event in an explicit `NodeIdentity { peer, node }` plus monotonic transport sequence. Reconnect/reorder/divergence policy therefore does not pretend the world revision counter alone is a cross-peer identity or conflict solution.

## Performance / representation choices

- One terminal-focused runtime dependency (`crossterm`) provides portable raw-key events and terminal restoration; `nix` is dev-only for real PTY qualification.
- 144x20 connected realm = 2880 compact enum cells; terminal rendering exposes a moving 48x20 (960-cell) district-scale viewport without making viewport offsets world identity.
- Rendering sends text frames only locally. Federation carries bounded semantic events/snapshots, not rendered frames.
- Knowledge progression likewise records compact semantic `LearningEvent` deltas; scoring and rewards are deterministic integer state transitions.
- Review scheduling is event-sequence based and bounded (`12` cards, max interval `32` learning events), making the state compact enough for future federation and exact replay.
- Edit expansion is hard-bounded (256 cells, flood fill 128 by default) before mutation.
- Flood fill uses fixed neighbor ordering; line rasterization and stamp contents are deterministic.
- The event log in the playable process keeps only the latest 64 local edit events.
- Grid Pulse is integer action-sequence state (8 ticks/phase, 32 ticks/cycle), not wall-clock state. Archive discovery, a 3-bit district visit set, a 2-bit cache set, bounded signal shards, one gate bit, 6-point signal integrity, six field-notes, three per-district encounter-cycle cursors, and bounded hazard-contact/desync counters keep the local exploration loop deterministic and cheap to replay/render.
- Governance state has its own monotonic revision; world tile revisions are not spuriously incremented by votes. A passed vote changes later edit validation, which is demonstrated by both automated and scripted terminal E2E tests.
- Federation keeps DGF1 semantic tags stable as `world=1`, `learning=2`, `governance=3`, `interaction=4`. Learning and interaction use separate per-subject cursors; interaction application atomically projects synthesis mastery, entity state, and trust-mark authority.
- DGS1/DGC1 keep their outer framing while snapshot semantic/world schema is explicitly version 4. Schema 4 nibble-packs the eight stable material IDs (two cells per byte); raw-tile schemas 2/3 remain explicit decoder paths. Projected mastery/entity/cursor state is authoritative at the trusted snapshot cursor; retained interaction tails are bounded audit suffixes, not a second state authority.
- The Phase 20/21 qualified cross-domain path emits seven DGF1 packets `[86, 86, 86, 86, 91, 91, 91]` bytes (617 total), each below the historical 960-byte one-district raw-cell floor (and far below the 2880-cell full-realm floor). With the expanded world, the qualified cold semantic snapshot is **2257 bytes**, split into **3 DGC1 chunks / 2413 chunk-wire bytes**; one post-snapshot semantic delta is **107 bytes**; rendered-frame transport bytes remain exactly 0.
- `DGPX` presence summaries are bounded to 96 bytes and carry authenticated-node identity metadata, local session identity/role, global coordinate/district, and pulse phase. They are deliberately advisory: they are not a `SemanticEvent`, cannot mutate `ReplicaState`, and do not grant realm capabilities.

## Development and release verification

```bash
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets -- --test-threads=1
node --test tests/web_core.mjs
cargo build --release
cargo package
cargo publish --dry-run
```

The same checks are exposed through the project `bridge.yml` where applicable. The release CLI artifact is `target/release/dialectic-grid`; Cargo packaging produces `target/package/dialectic-grid-<version>.crate`. The web artifact is the unmodified `web/` directory, suitable for GitHub Pages or any equivalent static host.

See `docs/ROADMAP.md` for the next federation, knowledge progression, multiplayer electorate, and advanced governance-experiment slices.
