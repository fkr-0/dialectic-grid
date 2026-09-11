use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_save(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "dialectic-grid-{label}-{}-{nonce}.save",
        std::process::id()
    ))
}

#[test]
fn cold_load_restores_identity_and_observer_access_control() {
    let path = temp_save("observer-load");
    let _ = fs::remove_file(&path);
    let path_text = path.to_string_lossy();

    let first = run_line_session_with(
        &["--identity", "spectator_7", "--observe"],
        &format!("east\nsave {path_text}\nq\n"),
    );
    assert!(first.contains("spectator_7"));
    assert!(first.contains("OBSERVER"));

    let second = run_line_session(&format!("load {path_text}\nbuild on\nq\n"));
    assert!(second.contains("SESSION RESTORED: 1 replay commands"));
    assert!(second.contains("spectator_7"));
    assert!(second.contains("OBSERVER"));
    assert!(second.contains("OBSERVER LOCK"));

    fs::remove_file(path).unwrap();
}

#[test]
fn deterministic_hazard_state_replays_across_cold_load() {
    let path = temp_save("hazard-load");
    let _ = fs::remove_file(&path);
    let path_text = path.to_string_lossy();

    // Reuse the public gate route, then continue along the guaranteed y=11 Annex
    // spine. The 69th successful movement lands on x=66 during blue-hour, so the
    // authored Archive Static hazard deterministically drains integrity 6 -> 4.
    let mut route = String::new();
    for _ in 0..6 {
        route.push_str("south\n");
    }
    for _ in 0..11 {
        route.push_str("east\n");
    }
    route.push_str("south\n");
    for _ in 0..51 {
        route.push_str("east\n");
    }
    route.push_str(&format!("inventory\nsave {path_text}\nq\n"));

    let first = run_line_session(&route);
    assert!(first.contains("HAZARD HIT"), "{first}");
    assert!(first.contains("integrity=4/6 hazard-contacts=1"), "{first}");
    assert!(
        first.contains("SESSION SAVED: 70 replay commands"),
        "{first}"
    );

    let second = run_line_session(&format!("load {path_text}\ninventory\nq\n"));
    assert!(
        second.contains("SESSION RESTORED: 70 replay commands"),
        "{second}"
    );
    assert!(
        second.contains("integrity=4/6 hazard-contacts=1"),
        "{second}"
    );

    fs::remove_file(path).unwrap();
}

#[test]
fn connected_district_position_and_local_progress_replay_across_cold_load() {
    let path = temp_save("district-load");
    let _ = fs::remove_file(&path);
    let path_text = path.to_string_lossy();

    // Deterministic public route: y=10 crosses the first ink wall aperture,
    // then y=11 crosses the brick wall and the Cypher Yard/Annex district gate.
    let mut route = String::new();
    for _ in 0..6 {
        route.push_str("south\n");
    }
    for _ in 0..11 {
        route.push_str("east\n");
    }
    route.push_str("south\n");
    for _ in 0..33 {
        route.push_str("east\n");
    }
    route.push_str(&format!("save {path_text}\nq\n"));

    let first = run_line_session(&route);
    assert!(first.contains("DISTRICT TRANSIT: Archive Annex"), "{first}");
    assert!(
        first.contains("SESSION SAVED: 51 replay commands"),
        "{first}"
    );

    let second = run_line_session(&format!("load {path_text}\nwhoami\ndistricts\nq\n"));
    assert!(
        second.contains("SESSION RESTORED: 51 replay commands"),
        "{second}"
    );
    assert!(
        second.contains("district=archive-annex pos=48,11"),
        "{second}"
    );
    assert!(second.contains("current=archive-annex"), "{second}");

    fs::remove_file(path).unwrap();
}

fn run_line_session(input: &str) -> String {
    run_line_session_with(&[], input)
}

fn run_line_session_with(extra_args: &[&str], input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
        .args(["--line", "--size", "80x24"])
        .args(extra_args)
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn line_terminal_save_then_cold_load_replays_world_and_player_state() {
    let path = temp_save("cold-load");
    let _ = fs::remove_file(&path);
    let path_text = path.to_string_lossy();

    let first = run_line_session(&format!(
        "east\neast\nbuild on\nput 7 4\nsave {path_text}\nq\n"
    ));
    assert!(first.contains("SESSION SAVED: 4 replay commands"));
    assert!(path.exists());

    let second = run_line_session(&format!("load {path_text}\nwest\nq\n"));
    assert!(second.contains("SESSION RESTORED: 4 replay commands"));
    // Loading restores x=6; one west movement must render x=5 rather than genesis x=3.
    assert!(second.contains("POS 05,04"), "{second}");
    assert!(second.contains("WORLD REV 0001"), "{second}");

    fs::remove_file(path).unwrap();
}

#[test]
fn provenance_audit_is_complete_exportable_replay_verified_and_non_overwriting() {
    let save_path = temp_save("provenance-save");
    let audit_path = temp_save("provenance-audit").with_extension("audit.jsonl");
    let _ = fs::remove_file(&save_path);
    let _ = fs::remove_file(&audit_path);
    let save_text = save_path.to_string_lossy();
    let audit_text = audit_path.to_string_lossy();

    let first = run_line_session(&format!(
        "east\neast\nbuild on\nput 7 4\naudit\naudit export {audit_text}\nsave {save_text}\nq\n"
    ));
    assert!(
        first.contains("AUDIT VERIFIED: 1 immutable edit records"),
        "{first}"
    );
    assert!(first.contains("AUDIT EXPORTED: 1 records"), "{first}");
    assert!(
        first.contains("SESSION SAVED: 4 replay commands"),
        "{first}"
    );

    let exported = fs::read_to_string(&audit_path).unwrap();
    let lines = exported.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 1, "{exported}");
    assert!(lines[0].contains("\"audit_sequence\":1"), "{exported}");
    assert!(
        lines[0].contains("\"actor\":\"local-player\""),
        "{exported}"
    );
    assert!(
        lines[0].contains("\"change_description\":\"set 7,4 -> brick; 1 cell(s) changed\""),
        "{exported}"
    );
    assert!(lines[0].contains("\"recorded_at_unix_ms\":"), "{exported}");
    assert!(lines[0].contains("\"previous_hash\":\"0000000000000000000000000000000000000000000000000000000000000000\""), "{exported}");

    let second = run_line_session(&format!("load {save_text}\naudit\nq\n"));
    assert!(
        second.contains("SESSION RESTORED: 4 replay commands, 1 audited edits"),
        "{second}"
    );
    assert!(
        second.contains("AUDIT VERIFIED: 1 immutable edit records"),
        "{second}"
    );

    let overwrite = run_line_session(&format!("load {save_text}\naudit export {audit_text}\nq\n"));
    assert!(
        overwrite.contains("AUDIT EXPORT REJECTED: I/O error"),
        "{overwrite}"
    );
    assert_eq!(fs::read_to_string(&audit_path).unwrap(), exported);

    fs::remove_file(save_path).unwrap();
    fs::remove_file(audit_path).unwrap();
}

#[test]
fn corrupted_save_is_rejected_without_replacing_live_session_state() {
    let path = temp_save("corrupt-load");
    let _ = fs::remove_file(&path);
    let path_text = path.to_string_lossy();
    let first = run_line_session(&format!("east\nsave {path_text}\nq\n"));
    assert!(first.contains("SESSION SAVED: 1 replay commands"));

    let mut bytes = fs::read(&path).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&path, bytes).unwrap();

    let second = run_line_session(&format!("east\neast\nload {path_text}\nq\n"));
    assert!(second.contains("LOAD REJECTED: session save checksum mismatch"));
    // Failed load leaves the two live movements intact at x=6.
    assert!(second.contains("POS 06,04"), "{second}");

    fs::remove_file(path).unwrap();
}
