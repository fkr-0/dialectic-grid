#![cfg(unix)]

use std::ffi::OsString;
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use nix::pty::{openpty, Winsize};
use nix::sys::termios::{tcgetattr, LocalFlags, Termios};
use nix::unistd::{dup, pipe};

const WAIT: Duration = Duration::from_secs(5);

#[test]
fn closed_stdout_pipe_uses_unix_sigpipe_instead_of_panicking() {
    let (read_end, write_end) = pipe().expect("create closed stdout pipe");
    drop(read_end);

    let output = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
        .arg("--demo")
        .env("NO_COLOR", "1")
        .stdout(Stdio::from(write_end))
        .stderr(Stdio::piped())
        .output()
        .expect("run with a closed stdout pipe");

    assert_eq!(output.status.signal(), Some(nix::libc::SIGPIPE));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("panicked"), "unexpected panic: {stderr}");
    assert!(
        !stderr.contains("Broken pipe"),
        "unexpected EPIPE panic: {stderr}"
    );
}

#[test]
fn observer_prompt_identifies_read_only_role_without_color() {
    let app = PtyApp::spawn(&["--observe"]);
    assert!(app.output_text().contains("OBSERVE [both]"));
    app.quit_and_assert_restored(b"q");
}

#[test]
fn key_help_discovers_persistence_without_moving_player() {
    let mut app = PtyApp::spawn(&[]);
    let help = app.send_and_wait(b"?", ":save :load");
    assert!(help.contains("POS 04,04 @"));
    let pending = app.send_and_wait(b":d", ":d");
    assert!(pending.contains("POS 04,04 @"), "command entry moved early");
    app.send_and_wait(b"\x1b", "COMMAND CANCELLED:");
    app.quit_and_assert_restored(b"q");
}

#[test]
fn row_23_and_24_prompts_stay_within_terminal_and_restore_flags() {
    for rows in [23, 24] {
        let mut app = PtyApp::spawn_with_size(80, rows, &[]);
        let output = app.output_text();
        assert!(output.contains("PLAY [both"), "rows={rows}: {output:?}");
        assert!(
            !output.contains(&format!("\x1b[{};1H", rows + 1)),
            "rows={rows}: prompt escaped terminal"
        );
        app.send_and_wait(b"?", ":save :load");
        app.quit_and_assert_restored(b"q");
    }
}

struct PtyApp {
    child: Child,
    master: File,
    slave: OwnedFd,
    before: Termios,
    output: Arc<Mutex<Vec<u8>>>,
}

#[test]
fn help_and_version_do_not_hide_malformed_known_option_values() {
    for (args, needle) in [
        (vec!["--help", "--size", "nope"], "render size:"),
        (vec!["--help", "--keys", "nope"], "input config:"),
        (vec!["--version", "--bind", "up="], "input config:"),
        (
            vec!["--help", "--identity", "bad identity"],
            "session identity:",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
            .args(args)
            .env_remove("DIALECTIC_GRID_SIZE")
            .env_remove("DIALECTIC_GRID_KEYS")
            .env_remove("DIALECTIC_GRID_BINDINGS")
            .env("NO_COLOR", "1")
            .output()
            .expect("run immediate-exit semantic validation case");
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(needle), "unexpected stderr: {stderr}");
    }
}

#[test]
fn duplicate_switches_and_help_version_conflicts_fail_closed() {
    for (args, needle) in [
        (
            vec!["--demo", "--demo"],
            "--demo may be specified only once",
        ),
        (
            vec!["--observe", "--observe", "--demo"],
            "--observe may be specified only once",
        ),
        (vec!["--help", "-h"], "--help may be specified only once"),
        (
            vec!["--version", "-V"],
            "--version may be specified only once",
        ),
        (
            vec!["--help", "--version"],
            "--help and --version are mutually exclusive",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
            .args(args)
            .env("NO_COLOR", "1")
            .output()
            .expect("run duplicate CLI switch validation case");
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(needle), "unexpected stderr: {stderr}");
    }
}

impl PtyApp {
    fn spawn(extra_args: &[&str]) -> Self {
        Self::spawn_with_size(80, 24, extra_args)
    }

    fn output_text(&self) -> String {
        String::from_utf8_lossy(&self.output.lock().expect("PTY output lock")).into_owned()
    }

    fn spawn_with_size(columns: u16, rows: u16, extra_args: &[&str]) -> Self {
        let pty = openpty(
            Some(&Winsize {
                ws_row: rows,
                ws_col: columns,
                ws_xpixel: 0,
                ws_ypixel: 0,
            }),
            None,
        )
        .expect("open real pseudo-terminal");
        let before = tcgetattr(&pty.slave).expect("read initial slave termios");

        let stdin_fd = dup(&pty.slave).expect("duplicate PTY slave for stdin");
        let stdout_fd = dup(&pty.slave).expect("duplicate PTY slave for stdout");
        let stderr_fd = dup(&pty.slave).expect("duplicate PTY slave for stderr");
        let mut command = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"));
        let size = format!("{columns}x{rows}");
        command
            .args(["--size", size.as_str()])
            .args(extra_args)
            .env_remove("DIALECTIC_GRID_SIZE")
            .env_remove("DIALECTIC_GRID_KEYS")
            .env_remove("DIALECTIC_GRID_BINDINGS")
            .env("NO_COLOR", "1")
            .stdin(Stdio::from(stdin_fd))
            .stdout(Stdio::from(stdout_fd))
            .stderr(Stdio::from(stderr_fd));
        let child = command.spawn().expect("spawn dialectic-grid under PTY");

        let reader_fd = dup(&pty.master).expect("duplicate PTY master for reader");
        let output = Arc::new(Mutex::new(Vec::new()));
        let output_reader = Arc::clone(&output);
        thread::spawn(move || {
            let mut reader = File::from(reader_fd);
            let mut buffer = [0_u8; 4096];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(count) => output_reader
                        .lock()
                        .expect("PTY output lock")
                        .extend_from_slice(&buffer[..count]),
                }
            }
        });

        let app = Self {
            child,
            master: File::from(pty.master),
            slave: pty.slave,
            before,
            output,
        };
        let expected_prompt = if extra_args.contains(&"--observe") {
            "OBSERVE"
        } else {
            "PLAY"
        };
        app.wait_for_since(0, expected_prompt);
        let raw = tcgetattr(&app.slave).expect("read active raw termios");
        assert!(
            !raw.local_flags.contains(LocalFlags::ECHO),
            "interactive PTY must disable echo while active"
        );
        assert!(
            !raw.local_flags.contains(LocalFlags::ICANON),
            "interactive PTY must disable canonical line buffering while active"
        );
        app
    }

    fn checkpoint(&self) -> usize {
        self.output.lock().expect("PTY output lock").len()
    }

    fn write_raw(&mut self, bytes: &[u8]) {
        self.master.write_all(bytes).expect("write PTY input bytes");
        self.master.flush().expect("flush PTY input bytes");
    }

    fn send_and_wait(&mut self, bytes: &[u8], needle: &str) -> String {
        let start = self.checkpoint();
        self.write_raw(bytes);
        self.wait_for_since(start, needle)
    }

    fn wait_for_since(&self, start: usize, needle: &str) -> String {
        let deadline = Instant::now() + WAIT;
        loop {
            let snapshot = self.output.lock().expect("PTY output lock").clone();
            let start = start.min(snapshot.len());
            let text = String::from_utf8_lossy(&snapshot[start..]).into_owned();
            if text.contains(needle) {
                return text;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {needle:?}; PTY tail was {:?}",
                text.chars()
                    .rev()
                    .take(800)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>()
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn quit_and_assert_restored(self, key: &[u8]) {
        self.quit_and_assert_restored_waiting_for(key, "SIGN-OFF: local node closed cleanly.");
    }

    fn quit_and_assert_restored_waiting_for(mut self, key: &[u8], needle: &str) {
        let evidence = self.send_and_wait(key, needle);
        assert!(evidence.contains("SIGN-OFF"));
        let deadline = Instant::now() + WAIT;
        loop {
            match self.child.try_wait().expect("poll PTY child") {
                Some(status) => {
                    assert!(status.success(), "PTY child exited with {status}");
                    break;
                }
                None if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                None => {
                    let _ = self.child.kill();
                    panic!("PTY child did not exit after quit/interrupt");
                }
            }
        }
        let after = tcgetattr(&self.slave).expect("read restored slave termios");
        for flag in [LocalFlags::ECHO, LocalFlags::ICANON] {
            assert_eq!(
                after.local_flags.contains(flag),
                self.before.local_flags.contains(flag),
                "terminal flag {flag:?} was not restored"
            );
        }
    }
}

#[test]
fn non_utf8_environment_overrides_fail_closed_with_named_diagnostics() {
    for name in [
        "DIALECTIC_GRID_SIZE",
        "DIALECTIC_GRID_KEYS",
        "DIALECTIC_GRID_BINDINGS",
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
            .arg("--demo")
            .env_remove("DIALECTIC_GRID_SIZE")
            .env_remove("DIALECTIC_GRID_KEYS")
            .env_remove("DIALECTIC_GRID_BINDINGS")
            .env(name, OsString::from_vec(vec![0xff]))
            .env("NO_COLOR", "1")
            .output()
            .expect("run non-UTF-8 environment validation case");
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(name),
            "unexpected stderr for {name}: {stderr}"
        );
        assert!(
            stderr.contains("UTF-8"),
            "unexpected stderr for {name}: {stderr}"
        );
    }

    let output = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
        .args(["--demo", "--size", "80x24"])
        .env("DIALECTIC_GRID_SIZE", "not-a-size")
        .env_remove("DIALECTIC_GRID_KEYS")
        .env_remove("DIALECTIC_GRID_BINDINGS")
        .env("NO_COLOR", "1")
        .output()
        .expect("run overridden invalid size environment case");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("DIALECTIC_GRID_SIZE"),
        "CLI size silently hid malformed environment size: {stderr}"
    );
}

impl Drop for PtyApp {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[test]
fn default_tty_moves_without_enter_runs_commands_and_preserves_collision() {
    let mut app = PtyApp::spawn(&[]);

    // One raw byte is sufficient: no newline is sent for either movement proof.
    let wasd = app.send_and_wait(b"d", "POS 05,04 @");
    assert!(wasd.contains("STEP: 5,4"));
    let hjkl = app.send_and_wait(b"h", "POS 04,04 @");
    assert!(hjkl.contains("STEP: 4,4"));

    // ':' enters the existing public command language. These commands create a solid
    // east neighbor through Game::execute; the following single raw 'd' must then be
    // rejected by the unchanged world collision path.
    app.send_and_wait(b":build on\r", "MODE FLIP: Builder");
    app.send_and_wait(b":mat brick\r", "KIT SELECT: brick");
    app.send_and_wait(b":put 5 4\r", "WORLD DELTA:");
    let blocked = app.send_and_wait(b"d", "BLOCKED: 5,4 is solid.");
    assert!(blocked.contains("POS 04,04 @"));

    // Execute an unrelated existing public command, then prove Esc cancels a pending one.
    let topics = app.send_and_wait(b":topics\r", "TOPIC DECK:");
    assert!(topics.contains("public-key"));
    let cancelled = app.send_and_wait(b":progress\x1b", "COMMAND CANCELLED:");
    assert!(cancelled.contains("POS 04,04 @"));

    app.quit_and_assert_restored(b"q");
}

#[test]
fn wasd_and_hjkl_profiles_exclude_the_other_family() {
    let mut wasd = PtyApp::spawn(&["--keys", "wasd"]);
    let rejected_hjkl = wasd.send_and_wait(b"l", "UNBOUND KEY: 'l'");
    assert!(rejected_hjkl.contains("POS 04,04 @"));
    wasd.send_and_wait(b"d", "POS 05,04 @");
    wasd.quit_and_assert_restored(b"q");

    let mut hjkl = PtyApp::spawn(&["--keys", "hjkl"]);
    let rejected_wasd = hjkl.send_and_wait(b"d", "UNBOUND KEY: 'd'");
    assert!(rejected_wasd.contains("POS 04,04 @"));
    hjkl.send_and_wait(b"l", "POS 05,04 @");
    hjkl.quit_and_assert_restored(b"q");
}

#[test]
fn custom_direction_override_is_exercised_through_real_tty() {
    let mut app = PtyApp::spawn(&["--keys", "wasd", "--bind", "right=r"]);
    let old_key = app.send_and_wait(b"d", "UNBOUND KEY: 'd'");
    assert!(old_key.contains("POS 04,04 @"));
    app.send_and_wait(b"r", "POS 05,04 @");
    app.quit_and_assert_restored(b"q");
}

#[test]
fn handled_ctrl_c_path_also_restores_terminal_flags() {
    let app = PtyApp::spawn(&[]);
    // Crossterm raw mode disables signal generation, so Ctrl-C arrives as a key event;
    // the product handles it as a bounded interrupt and the RAII raw-mode guard restores
    // echo/canonical mode before process exit.
    app.quit_and_assert_restored(b"\x03");
}

#[test]
fn ctrl_c_inside_command_entry_is_still_a_global_quit_and_restores_terminal_flags() {
    let mut app = PtyApp::spawn(&[]);
    app.send_and_wait(b":", "COMMAND ENTRY:");
    app.quit_and_assert_restored(b"\x03");
}

#[test]
fn command_language_quit_path_restores_terminal_flags() {
    let app = PtyApp::spawn(&[]);
    app.quit_and_assert_restored(b":q\r");
}

#[test]
fn modified_control_key_does_not_alias_a_movement_binding() {
    let mut app = PtyApp::spawn(&[]);
    let rejected = app.send_and_wait(b"\x04", "MODIFIED KEY:");
    assert!(rejected.contains("POS 04,04 @"));
    app.quit_and_assert_restored(b"q");
}

#[test]
fn one_row_tty_keeps_renderer_and_prompt_on_the_only_available_row() {
    let app = PtyApp::spawn_with_size(10, 1, &[]);
    let output = app.output_text();
    assert!(
        output.contains("PLAY [both"),
        "unexpected tiny-TTY output: {output:?}"
    );
    assert!(
        !output.contains("\x1b[2;1H"),
        "tiny TTY attempted to address a nonexistent second row: {output:?}"
    );
    app.quit_and_assert_restored_waiting_for(b"q", "SIGN-OFF:");
}

#[test]
fn line_mode_discards_overlong_command_before_processing_the_next_line() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
        .args(["--line", "--size", "80x4"])
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn bounded line-mode process");
    let mut script = vec![b'q'];
    script.extend(std::iter::repeat_n(b' ', 255));
    script.push(b'x');
    script.extend_from_slice(b"\nstory\nq\n");
    child
        .stdin
        .as_mut()
        .expect("line-mode stdin")
        .write_all(&script)
        .expect("write bounded line-mode script");
    drop(child.stdin.take());
    let output = child.wait_with_output().expect("collect line-mode output");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("COMMAND LIMIT:"),
        "unexpected stdout: {stdout}"
    );
    assert!(
        stdout.contains("MAIN STORY:"),
        "next command was not processed: {stdout}"
    );
    assert!(
        stdout.contains("SIGN-OFF:"),
        "quit after recovery did not run: {stdout}"
    );
}

#[test]
fn non_raw_modes_still_validate_cli_and_environment_input_configuration() {
    for args in [
        vec!["--demo", "--keys", "not-a-profile"],
        vec!["--line", "--bind", "up="],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
            .args(args)
            .env("NO_COLOR", "1")
            .output()
            .expect("run non-raw validation case");
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("input config:"),
            "unexpected stderr: {stderr}"
        );
    }

    for args in [vec!["--demo"], vec!["--line"]] {
        let output = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
            .args(args)
            .env("NO_COLOR", "1")
            .env("DIALECTIC_GRID_BINDINGS", "up=w,,left=a")
            .output()
            .expect("run environment validation case");
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("empty entry"),
            "unexpected stderr: {stderr}"
        );
    }
}

#[test]
fn mutually_exclusive_demo_and_line_modes_fail_closed() {
    let output = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
        .args(["--demo", "--line"])
        .env("NO_COLOR", "1")
        .output()
        .expect("run conflicting mode selection");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr)
        .contains("--demo and --line select incompatible execution modes"));
}

#[test]
fn help_does_not_hide_unknown_arguments_or_missing_option_values() {
    for (args, needle) in [
        (vec!["--help", "--typo"], "unknown argument '--typo'"),
        (vec!["--keys", "--demo"], "--keys requires a value"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
            .args(args)
            .env("NO_COLOR", "1")
            .output()
            .expect("run fail-closed CLI validation case");
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(needle), "unexpected stderr: {stderr}");
    }
}
