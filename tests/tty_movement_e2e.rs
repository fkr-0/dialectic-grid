#![cfg(unix)]

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use nix::pty::{openpty, Winsize};
use nix::sys::termios::{tcgetattr, LocalFlags, Termios};
use nix::unistd::dup;

const WAIT: Duration = Duration::from_secs(5);

struct PtyApp {
    child: Child,
    master: File,
    slave: OwnedFd,
    before: Termios,
    output: Arc<Mutex<Vec<u8>>>,
}

impl PtyApp {
    fn spawn(extra_args: &[&str]) -> Self {
        let pty = openpty(
            Some(&Winsize {
                ws_row: 24,
                ws_col: 80,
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
        command
            .args(["--size", "80x24"])
            .args(extra_args)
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
        app.wait_for_since(0, "PLAY [");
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

    fn quit_and_assert_restored(mut self, key: &[u8]) {
        let evidence = self.send_and_wait(key, "SIGN-OFF: local node closed cleanly.");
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
        assert!(stderr.contains("input config:"), "unexpected stderr: {stderr}");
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
        assert!(stderr.contains("empty entry"), "unexpected stderr: {stderr}");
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
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("--demo and --line select incompatible execution modes")
    );
}
