use std::process::Command as ProcessCommand;

use dialectic_grid::command::Command;
use dialectic_grid::render::{render_with_options, RenderOptions};
use dialectic_grid::{Game, KnowledgeDomain};

fn strip_ansi(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == 0x1b && bytes.get(index + 1) == Some(&b'[') {
            index += 2;
            while index < bytes.len() {
                let byte = bytes[index];
                index += 1;
                if (0x40..=0x7e).contains(&byte) {
                    break;
                }
            }
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).expect("renderer emits UTF-8")
}

#[test]
fn interactive_23_row_frame_keeps_all_world_rows_and_reserves_prompt_row() {
    let game = Game::starter();
    let frame = render_with_options(&game, RenderOptions::new(80, 23, false));
    assert_frame_shape(&frame, 80, 23);
    let lines: Vec<&str> = frame.lines().collect();
    for y in 0..20 {
        assert!(lines[2 + y].starts_with(&format!("{y:02} ")));
    }
    assert!(lines[22].starts_with("STATUS>"));
    assert!(!frame.contains("SEQ W:"));
    assert!(!frame.ends_with('\n'));
}

fn assert_frame_shape(frame: &str, columns: usize, rows: usize) {
    let lines: Vec<&str> = frame.lines().collect();
    assert_eq!(lines.len(), rows, "unexpected frame row count");
    for (index, line) in lines.iter().enumerate() {
        assert!(line.is_ascii(), "row {index} is not ASCII: {line:?}");
        assert_eq!(line.len(), columns, "row {index} width mismatch: {line:?}");
    }
}

#[test]
fn plain_80x24_is_exact_ascii_instrument_grid_with_full_world() {
    let game = Game::starter();
    let frame = render_with_options(&game, RenderOptions::new(80, 24, false));

    assert!(!frame.contains('\x1b'));
    assert!(
        !frame.ends_with('\n'),
        "full-screen frame must not scroll row 1"
    );
    assert_frame_shape(&frame, 80, 24);
    let lines: Vec<&str> = frame.lines().collect();

    assert!(lines[0].contains("[DIALECTIC GRID]"));
    assert!(lines[0].contains("[CYPHER YARD]"));
    assert!(lines[1].contains("MODE EXPLORE"));
    for y in 0..20 {
        assert!(
            lines[2 + y].starts_with(&format!("{y:02} ")),
            "world row {y} missing"
        );
    }

    // Representative semantic world cells keep stable ASCII glyphs without color.
    assert_eq!(lines[2 + 4].as_bytes()[3 + 4], b'@');
    assert_eq!(lines[2 + 9].as_bytes()[3 + 18], b'G');
    assert_eq!(lines[2 + 9].as_bytes()[3 + 28], b'R');
    assert_eq!(lines[2 + 16].as_bytes()[3 + 36], b'K');
    assert!(lines[2 + 10].contains("KNOW / MASTERY"));
    assert!(lines[22].starts_with("SEQ W:"));
    assert!(lines[23].starts_with("STATUS>"));
}

#[test]
fn ansi_and_plain_frames_have_identical_visible_layout() {
    let game = Game::starter();
    let plain = render_with_options(&game, RenderOptions::new(80, 24, false));
    let ansi = render_with_options(&game, RenderOptions::new(80, 24, true));

    assert!(ansi.contains('\x1b'));
    let visible = strip_ansi(&ansi);
    assert_eq!(visible, plain);
    assert_frame_shape(&visible, 80, 24);
}

#[test]
fn wide_layout_is_fixed_width_without_changing_world_geometry() {
    let game = Game::starter();
    let frame = render_with_options(&game, RenderOptions::new(120, 24, false));
    assert_frame_shape(&frame, 120, 24);

    let lines: Vec<&str> = frame.lines().collect();
    assert_eq!(lines[2 + 16].as_bytes()[3 + 36], b'K');
    assert!(lines[2 + 19].starts_with("19 X"));
    assert!(lines[2 + 19].contains("K LAB | G WALL | R BEAT"));
}

#[test]
fn major_states_are_distinct_without_relying_on_color() {
    let mut game = Game::starter();
    game.execute(Command::Builder(Some(true)));
    game.world.rules.public_build = false;
    game.player.resources.trust_marks = 1;
    game.status = "LOCATION LOCK: Key Exchange Lab required".into();

    let frame = render_with_options(&game, RenderOptions::new(80, 24, false));
    let lines: Vec<&str> = frame.lines().collect();
    assert!(lines[1].contains("MODE BUILD"));
    assert!(lines[2 + 8].contains("BUILD LOCKED"));
    assert!(lines[2 + 16].contains("TRUST / PROVENANCE"));
    assert!(lines[2 + 17].contains("MARKS 01"));
    assert!(lines[23].starts_with("WARN> LOCATION LOCK:"));
}

#[test]
fn mastery_and_review_channels_are_textual_and_renderer_is_pure() {
    let game = Game::starter();
    let before = game.clone();
    let frame = render_with_options(&game, RenderOptions::new(80, 24, true));
    assert_eq!(game, before, "rendering mutated authoritative game state");

    let visible = strip_ansi(&frame);
    assert!(visible.contains("PKC [........]   0%"));
    assert!(visible.contains("CONF [........]   0%"));
    assert!(visible.contains("REVIEW 00 CARDS"));
    assert_eq!(
        game.player
            .knowledge
            .level(KnowledgeDomain::PublicKeyCrypto),
        0
    );
}

#[test]
fn no_color_demo_process_contains_no_escape_bytes_and_is_exact_80x24() {
    let output = ProcessCommand::new(env!("CARGO_BIN_EXE_dialectic-grid"))
        .args(["--demo", "--size", "80x24"])
        .env("NO_COLOR", "1")
        .output()
        .expect("run deterministic demo");
    assert!(output.status.success());
    assert!(!output.stdout.contains(&0x1b));
    let stdout = String::from_utf8(output.stdout).expect("demo output is UTF-8");
    assert_frame_shape(&stdout, 80, 24);
}
