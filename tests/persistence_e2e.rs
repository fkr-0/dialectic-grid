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
