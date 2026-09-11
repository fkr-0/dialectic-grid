use crate::game::{Game, GameMode};
use crate::theme::{Role, Theme};
use crate::world::{Coord, KnowledgeDomain, MaterialId};

pub const DEFAULT_COLUMNS: usize = 80;
pub const DEFAULT_ROWS: usize = 24;
const WORLD_LANE_WIDTH: usize = 3 + 48;
const PANEL_GAP_WIDTH: usize = 3;
const METER_WIDTH: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderOptions {
    pub ansi: bool,
    pub columns: usize,
    pub rows: usize,
}

impl RenderOptions {
    pub const fn new(columns: usize, rows: usize, ansi: bool) -> Self {
        Self {
            ansi,
            columns,
            rows,
        }
    }
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self::new(DEFAULT_COLUMNS, DEFAULT_ROWS, false)
    }
}

pub fn render(game: &Game, ansi: bool) -> String {
    render_with_options(
        game,
        RenderOptions::new(DEFAULT_COLUMNS, DEFAULT_ROWS, ansi),
    )
}

pub fn render_with_options(game: &Game, options: RenderOptions) -> String {
    if options.columns == 0 || options.rows == 0 {
        return String::new();
    }

    let theme = Theme::new(options.ansi);
    let mut out = String::from(theme.screen_prelude());
    let mut rendered_rows = 0_usize;

    push_header_title(&mut out, theme, game, options.columns);
    rendered_rows += 1;
    if rendered_rows == options.rows {
        return without_final_newline(out);
    }

    push_instrument_header(&mut out, theme, game, options.columns);
    rendered_rows += 1;
    if rendered_rows == options.rows {
        return without_final_newline(out);
    }

    // A 24-row demo gets both history and status footers. A 23-row interactive
    // frame keeps the complete 20-row world and reserves the terminal's row 24
    // for the line-oriented `GRID>` prompt in main.
    let footer_rows = if options.rows >= 24 {
        2
    } else if options.rows >= 3 {
        1
    } else {
        0
    };
    let middle_rows = options.rows.saturating_sub(2 + footer_rows);
    let world_height = usize::try_from(game.world.height()).unwrap_or_default();
    let visible_world_rows = middle_rows.min(world_height);
    let y_start = world_view_start(game, visible_world_rows);

    for index in 0..middle_rows {
        let world_y = (index < visible_world_rows).then_some(y_start + index);
        push_world_panel_row(&mut out, theme, game, options.columns, index, world_y);
        rendered_rows += 1;
    }

    if footer_rows == 2 && rendered_rows < options.rows {
        push_sequence_footer(&mut out, theme, game, options.columns);
        rendered_rows += 1;
    }
    if footer_rows >= 1 && rendered_rows < options.rows {
        push_status_footer(&mut out, theme, game, options.columns);
        rendered_rows += 1;
    }

    while rendered_rows < options.rows {
        let mut line = StyledLine::new(options.columns);
        line.fill_to(options.columns, ' ', Role::Muted);
        out.push_str(&line.finish(theme));
        rendered_rows += 1;
    }

    without_final_newline(out)
}

fn without_final_newline(mut frame: String) -> String {
    if frame.ends_with('\n') {
        frame.pop();
    }
    frame
}

fn push_header_title(out: &mut String, theme: Theme, game: &Game, columns: usize) {
    let mut line = StyledLine::new(columns);
    line.push(Role::Frame, "+[");
    line.push(Role::Title, "DIALECTIC GRID");
    line.push(Role::Frame, "]--[");
    let district = game
        .world
        .district(game.player.pos)
        .map(|district| district.label().to_ascii_uppercase())
        .unwrap_or_else(|| "OFF GRID".into());
    line.push(Role::Good, &district);
    line.push(Role::Frame, "]--[");
    line.push(Role::Info, "LOCAL NODE 01");
    line.push(Role::Frame, "]");
    if columns > line.len() + 1 {
        line.fill_to(columns - 1, '-', Role::Frame);
    }
    line.push(Role::Frame, "+");
    out.push_str(&line.finish(theme));
}

fn push_instrument_header(out: &mut String, theme: Theme, game: &Game, columns: usize) {
    let mode = match game.mode {
        GameMode::Explore => "EXPLORE",
        GameMode::Builder => "BUILD",
    };
    let material = game.selected_material.def();
    let mut line = StyledLine::new(columns);
    line.push(Role::Label, "REV ");
    line.push(Role::Info, &format!("{:04}", game.world.revision()));
    line.push(Role::Frame, " | ");
    line.push(Role::Label, "GOV ");
    line.push(Role::Info, &format!("{:04}", game.governance.revision()));
    line.push(Role::Frame, " | ");
    line.push(Role::Label, "MODE ");
    line.push(
        if game.mode == GameMode::Builder {
            Role::Good
        } else {
            Role::Info
        },
        &format!("{mode:<7}"),
    );
    line.push(Role::Frame, " | ");
    line.push(Role::Label, "POS ");
    line.push(
        Role::Player,
        &format!("{:02},{:02} @", game.player.pos.x, game.player.pos.y),
    );
    line.push(Role::Frame, " | ");
    line.push(Role::Label, "KIT ");
    line.push(
        Theme::material_role(game.selected_material),
        &format!("{:<11} {}", material.key, material.glyph),
    );
    line.push(Role::Frame, " | ");
    line.push(Role::Label, "DLT ");
    line.push(Role::Info, &format!("{:02}", game.events.len()));
    out.push_str(&line.finish(theme));
}

fn push_world_panel_row(
    out: &mut String,
    theme: Theme,
    game: &Game,
    columns: usize,
    panel_row: usize,
    world_y: Option<usize>,
) {
    let mut line = StyledLine::new(columns);
    let map_columns = columns.min(WORLD_LANE_WIDTH);
    if map_columns >= 3 {
        if let Some(world_y) = world_y {
            let y = i32::try_from(world_y).unwrap_or_default();
            line.push(Role::Muted, &format!("{y:02} "));
            let available_cells = map_columns.saturating_sub(3);
            let world_width = usize::try_from(game.world.width()).unwrap_or_default();
            let visible_cells = available_cells.min(world_width);
            let x_start = world_view_x_start(game, visible_cells);
            for x in x_start..x_start + visible_cells {
                push_world_cell(&mut line, game, x, world_y);
            }
            line.fill_to(map_columns, ' ', Role::Muted);
        } else {
            line.fill_to(map_columns, ' ', Role::Muted);
        }
    } else {
        line.fill_to(map_columns, ' ', Role::Muted);
    }

    if columns > WORLD_LANE_WIDTH + PANEL_GAP_WIDTH {
        line.fill_to(WORLD_LANE_WIDTH, ' ', Role::Muted);
        line.push(Role::Frame, " | ");
        let side_width = columns.saturating_sub(WORLD_LANE_WIDTH + PANEL_GAP_WIDTH);
        let (role, content) = sidebar_row(game, panel_row, side_width);
        line.push(role, &content);
    }

    out.push_str(&line.finish(theme));
}

fn push_world_cell(line: &mut StyledLine, game: &Game, x: usize, y: usize) {
    let coord = Coord::new(
        i32::try_from(x).unwrap_or_default(),
        i32::try_from(y).unwrap_or_default(),
    );
    if game.player.pos == coord {
        line.push_char(Role::Player, '@');
        return;
    }
    if let Some(landmark) = game.world.landmarks.iter().find(|item| item.coord == coord) {
        line.push_char(Role::Landmark, landmark.glyph);
        return;
    }
    if let Some(fixture) = game.world.fixture_at(coord) {
        line.push_char(Role::Rare, fixture.glyph);
        return;
    }
    if let Some(hazard) = game.world.hazard_at(coord) {
        line.push_char(Role::Warning, hazard.glyph);
        return;
    }
    if let Some(encounter) = game.roaming_encounter_at(coord) {
        line.push_char(Role::Rare, encounter.glyph);
        return;
    }
    let material = game.world.tile(coord).unwrap_or(MaterialId::Concrete);
    line.push_char(Theme::material_role(material), material.def().glyph);
}

fn sidebar_row(game: &Game, row: usize, width: usize) -> (Role, String) {
    let pkc = KnowledgeDomain::PublicKeyCrypto;
    let mastery = game.player.knowledge.mastery_basis_points(pkc);
    let confidence = game.player.knowledge.confidence_basis_points(pkc);
    let mode = match game.mode {
        GameMode::Explore => "EXPLORE",
        GameMode::Builder => "BUILD",
    };
    let (role, text) = match row {
        0 => (
            Role::Label,
            format!(
                "SYS / {} / {}",
                game.session_role.key().to_ascii_uppercase(),
                game.exploration.phase().key().to_ascii_uppercase()
            ),
        ),
        1 => (
            Role::Player,
            format!(
                "{} {} @ {:03},{:02}",
                game.player.id,
                game.world
                    .district(game.player.pos)
                    .map_or("off-grid", |district| district.key()),
                game.player.pos.x,
                game.player.pos.y
            ),
        ),
        2 => (Role::Info, format!("MODE {mode}")),
        3 => (
            Theme::material_role(game.selected_material),
            format!(
                "KIT {} {}",
                game.selected_material.def().key,
                game.selected_material.def().glyph
            ),
        ),
        4 => (
            Role::Info,
            format!("WORLD REV {:04}", game.world.revision()),
        ),
        5 => (Role::Info, format!("DELTAS {:04}", game.events.len())),
        6 => (Role::Label, "GOV / RULES".into()),
        7 => (
            Role::Info,
            format!("GOV-REV {:04}", game.governance.revision()),
        ),
        8 => (
            if game.world.rules.public_build {
                Role::Good
            } else {
                Role::Warning
            },
            format!(
                "BUILD {}",
                if game.world.rules.public_build {
                    "PUBLIC"
                } else {
                    "LOCKED"
                }
            ),
        ),
        9 => (
            Role::Info,
            format!("EDIT MAX {}", game.world.rules.max_edit_cells),
        ),
        10 => (Role::Label, "KNOW / MASTERY".into()),
        11 => (
            Role::Info,
            format!("FOCUS {}", game.player.topic_focus.key()),
        ),
        12 => (
            Role::Good,
            format!("XP {} REP {}", game.player.xp, game.player.reputation),
        ),
        13 => (
            Role::Good,
            format!(
                "PKC {} {:3}%",
                meter(mastery, METER_WIDTH),
                percent(mastery)
            ),
        ),
        14 => (
            Role::Info,
            format!(
                "CONF {} {:3}%",
                meter(confidence, METER_WIDTH),
                percent(confidence)
            ),
        ),
        15 => (
            Role::Info,
            format!("REVIEW {:02} CARDS", game.review_schedule.len()),
        ),
        16 => (Role::Rare, "TRUST / PROVENANCE".into()),
        17 => (
            if game.player.resources.trust_marks > 0 {
                Role::Rare
            } else {
                Role::Muted
            },
            format!(
                "MARKS {:02} PARTS {:03} NOTES {:02}",
                game.player.resources.trust_marks,
                game.player.resources.cipher_parts,
                game.exploration.field_notes(),
            ),
        ),
        18 => (
            Role::Info,
            format!(
                "LEARN {:04} FRAG {}/{}",
                game.learning_events.len(),
                game.exploration.discovered_sites(),
                crate::exploration::TOTAL_EXPLORATION_SITES
            ),
        ),
        19 => (Role::Landmark, "K LAB | G WALL | R BEAT".into()),
        20 => (Role::Muted, "@ YOU | # BRICK | % INK".into()),
        21 => (Role::Rare, "+ CIPHER | X ARCHIVE | & ROAM".into()),
        22 => (Role::Muted, "WASD MOVE | ? HELP | Q QUIT".into()),
        _ => (Role::Muted, String::new()),
    };
    (role, truncate_ascii(&text, width))
}

fn push_sequence_footer(out: &mut String, theme: Theme, game: &Game, columns: usize) {
    let activity = game
        .events
        .len()
        .saturating_add(game.learning_events.len())
        .saturating_add(usize::try_from(game.governance.revision()).unwrap_or(usize::MAX));
    let mut line = StyledLine::new(columns);
    line.push(Role::Label, "SEQ ");
    line.push(Role::Info, &format!("W:{:04}", game.world.revision()));
    line.push(Role::Frame, " ");
    line.push(Role::Info, &format!("G:{:04}", game.governance.revision()));
    line.push(Role::Frame, " ");
    line.push(Role::Good, &format!("L:{:04}", game.learning_events.len()));
    line.push(Role::Frame, " ");
    line.push(Role::Info, &format!("R:{:02}", game.review_schedule.len()));
    line.push(Role::Frame, " | BEAT ");
    line.push(Role::Good, &activity_grid(activity));
    out.push_str(&line.finish(theme));
}

fn push_status_footer(out: &mut String, theme: Theme, game: &Game, columns: usize) {
    let (role, label) = status_role(&game.status);
    let prefix = format!("{label}> ");
    let mut line = StyledLine::new(columns);
    line.push(role, &prefix);
    let remaining = columns.saturating_sub(line.len());
    line.push(role, &truncate_with_marker(&game.status, remaining));
    out.push_str(&line.finish(theme));
}

fn status_role(status: &str) -> (Role, &'static str) {
    let upper = status.to_ascii_uppercase();
    if ["DENIED", "LOCK", "BLOCKED", "BAD CUT", "ERROR"]
        .iter()
        .any(|needle| upper.contains(needle))
    {
        (Role::Warning, "WARN")
    } else if [
        "QUEST CLEAR",
        "UNLOCK",
        "TRUST",
        "PROVENANCE",
        "ROAMING FIND",
        "FIELD GROUND",
    ]
    .iter()
    .any(|needle| upper.contains(needle))
    {
        (Role::Rare, "RARE")
    } else if ["WORLD DELTA", "STAGE PASS", "STEP:", "VOTE CAST"]
        .iter()
        .any(|needle| upper.contains(needle))
    {
        (Role::Good, "OK")
    } else {
        (Role::Info, "STATUS")
    }
}

fn world_view_start(game: &Game, visible_rows: usize) -> usize {
    let height = usize::try_from(game.world.height()).unwrap_or_default();
    if visible_rows >= height {
        return 0;
    }
    let player_y = usize::try_from(game.player.pos.y.max(0)).unwrap_or_default();
    player_y
        .saturating_sub(visible_rows / 2)
        .min(height.saturating_sub(visible_rows))
}

fn world_view_x_start(game: &Game, visible_cells: usize) -> usize {
    let width = usize::try_from(game.world.width()).unwrap_or_default();
    if visible_cells >= width {
        return 0;
    }
    let player_x = usize::try_from(game.player.pos.x.max(0)).unwrap_or_default();
    player_x
        .saturating_sub(visible_cells / 2)
        .min(width.saturating_sub(visible_cells))
}

fn meter(basis_points: u16, width: usize) -> String {
    let filled = usize::from(basis_points)
        .saturating_mul(width)
        .div_ceil(10_000);
    format!(
        "[{}{}]",
        "#".repeat(filled.min(width)),
        ".".repeat(width.saturating_sub(filled.min(width)))
    )
}

fn percent(basis_points: u16) -> u16 {
    basis_points.saturating_add(50) / 100
}

fn activity_grid(activity: usize) -> String {
    let active = activity.min(16);
    let mut out = String::from("[");
    for index in 0..16 {
        if index > 0 && index % 4 == 0 {
            out.push('|');
        }
        out.push(if index < active { '#' } else { '.' });
    }
    out.push(']');
    out
}

fn truncate_ascii(text: &str, width: usize) -> String {
    ascii_chars(text).take(width).collect()
}

fn truncate_with_marker(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let chars: Vec<char> = ascii_chars(text).collect();
    if chars.len() <= width {
        return chars.into_iter().collect();
    }
    if width == 1 {
        return ">".into();
    }
    let mut out: String = chars.into_iter().take(width - 1).collect();
    out.push('>');
    out
}

fn ascii_chars(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars().map(|character| match character {
        ' '..='~' => character,
        '\t' | '\n' | '\r' => ' ',
        _ => '?',
    })
}

pub fn material_catalog() -> String {
    MaterialId::ALL
        .iter()
        .map(|material| {
            let def = material.def();
            let lock = match def.unlock {
                Some((domain, level)) => format!("{}:{level}", domain.label()),
                None => "open".into(),
            };
            format!("{}={} [{lock}]", def.key, def.glyph)
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

struct StyledLine {
    width: usize,
    cells: Vec<(char, Role)>,
}

impl StyledLine {
    fn new(width: usize) -> Self {
        Self {
            width,
            cells: Vec::with_capacity(width),
        }
    }

    fn len(&self) -> usize {
        self.cells.len()
    }

    fn push(&mut self, role: Role, text: &str) {
        for character in ascii_chars(text) {
            if self.cells.len() >= self.width {
                break;
            }
            self.cells.push((character, role));
        }
    }

    fn push_char(&mut self, role: Role, character: char) {
        if self.cells.len() < self.width {
            self.cells
                .push((if character.is_ascii() { character } else { '?' }, role));
        }
    }

    fn fill_to(&mut self, target: usize, character: char, role: Role) {
        let target = target.min(self.width);
        while self.cells.len() < target {
            self.push_char(role, character);
        }
    }

    fn finish(mut self, theme: Theme) -> String {
        self.fill_to(self.width, ' ', Role::Muted);
        let mut out = String::new();
        let mut index = 0;
        while index < self.cells.len() {
            let role = self.cells[index].1;
            let start = index;
            while index < self.cells.len() && self.cells[index].1 == role {
                index += 1;
            }
            let text: String = self.cells[start..index]
                .iter()
                .map(|(character, _)| *character)
                .collect();
            out.push_str(&theme.paint(role, &text));
        }
        out.push('\n');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meters_and_activity_grid_are_ascii_and_fixed_width() {
        assert_eq!(meter(0, 8), "[........]");
        assert_eq!(meter(5_000, 8), "[####....]");
        assert_eq!(meter(10_000, 8), "[########]");
        assert_eq!(activity_grid(5), "[####|#...|....|....]");
    }

    #[test]
    fn truncation_marks_overflow_without_unicode() {
        assert_eq!(truncate_with_marker("abcdef", 4), "abc>");
        assert_eq!(truncate_with_marker("ok", 4), "ok");
        assert_eq!(truncate_ascii("a—b", 3), "a?b");
    }
}
