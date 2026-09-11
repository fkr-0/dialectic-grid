# Dialectic Grid terminal visual system

`dialectic-grid-ui-style` defines a terminal-native visual language for the current line-oriented renderer. It is intentionally original: underground-computing, system-console, sampler/sequencer, marker/stencil, and cyberpunk influences are treated as design ingredients rather than references to any specific artist, record, logo, game, film, or brand.

## Rendering contract

The renderer remains a pure view over authoritative `Game` / `World` semantic state. No terminal frame, ANSI sequence, viewport choice, or decorative meter is network or replay authority.

At the common 80x24 target the frame is deliberately rigid:

```text
row 01      boxed identity / district / local-node header
row 02      revision + governance + mode + position + selected-kit instrumentation
rows 03-22  48-column viewport into authoritative 144x20 realm, instrument lane at right
row 23      event/replay sequencer lane
row 24      bounded status / warning / unlock message
```

The current district-scale viewport remains fully legible at 80x24. The authoritative realm is 144x20 with three stable 48-column districts; the renderer follows the player's **global** coordinate and chooses a local viewport start without altering coordinates or transmitting viewport state. Wider terminals may expose more world cells and give the semantic instrument lane more breathing room, but viewport geometry never becomes gameplay representation or federation identity.

## Visual grammar

- Structure is ASCII only: `+ - | [ ] : # % @ > < = / . ^ ! ? ~` and alphanumerics. No width-ambiguous decorative Unicode.
- ANSI-on rendering pins only the standard ANSI black background (`40`) so the instrument surface remains dark even when the host terminal defaults to a light theme. `NO_COLOR` / ANSI-off never emits a background code and therefore leaves the user's terminal untouched.
- Box lines and quiet terrain use dark/bright-black gray.
- Cyan is the primary information/data channel.
- Acid/bright green is success, learning, and constructive signal.
- Amber is player focus and warning/lock state.
- Magenta is rare: unlock/provenance/cipher emphasis only, never ordinary body copy.
- Color is additive. Labels, glyphs, prefixes (`WARN`, `LOCK`, `MODE`, `GOV`, `SEQ`) and ASCII meters carry the same meaning with ANSI disabled.
- Graffiti/marker energy is bounded to district identity, `%` ink-wall cells, and rare provenance/unlock emphasis. It never replaces body copy.
- Music/sequencer influence appears where it has semantic meaning: revision/event history is a `SEQ` lane, mastery/confidence use compact meter cells, and replay/card state reads like a small sampler/status deck.

## Theme/token boundary

`src/theme.rs` is the only module allowed to own raw SGR escape strings. Render code chooses semantic `Role` values and material roles. World/material definitions remain gameplay data and must not carry ANSI presentation codes.

The palette deliberately uses only standard 16-color SGR foreground attributes plus the standard black background so the styled path remains useful on old terminals. `NO_COLOR` or a non-TTY output path disables ANSI completely while preserving byte-for-byte layout width after escape stripping.

## Semantic distinctions

| State | Glyph/text channel | Color role when available |
| --- | --- | --- |
| player | `@`, `POS`, explicit `PLAYER` label | amber |
| landmark / learning node | stable uppercase landmark glyph + label | cyan |
| build mode | `MODE BUILD`, selected `KIT`, material glyph | white/cyan |
| knowledge/mastery | `PKC`, percentage, ASCII meter | green/cyan |
| governance | `GOV`, revision, `PUBLIC/LOCKED` text | cyan/amber |
| warning / denied / location lock | `WARN` or `LOCK` prefix + status text | amber |
| pulse-gated world hazard | stable `^` cell + `HAZARD HIT/DESYNC` status | amber |
| trust/provenance/unlock | explicit `TRUST` / unlock text | rare magenta |
| world/event history | `SEQ`, revisions and delta counters | cyan/gray |

## Qualification requirements

Focused tests must prove:

1. ANSI-on and ANSI-off frames have identical visible text/layout after stripping SGR.
2. Every visible 80x24 line is exactly 80 columns and the frame is exactly 24 rows.
3. Wider frames keep deterministic width; viewport selection remains a pure function of the global player coordinate and never mutates the 144x20 world.
4. Player, landmarks, build state, governance, knowledge, warnings, and provenance have non-color textual/glyph distinctions.
5. `NO_COLOR` / ANSI-off output contains no escape byte.
6. Rendering does not mutate semantic game, learning, governance, world, or replay state.

Visual evidence should capture deterministic `--demo` output at 80x24 and at least one wider width, with both ANSI and plain transcript artifacts where practical.
