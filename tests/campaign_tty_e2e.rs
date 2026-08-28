#![cfg(unix)]

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::OwnedFd;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use dialectic_grid::world::{Coord, World};
use nix::pty::{openpty, Winsize};
use nix::sys::termios::{tcgetattr, LocalFlags, Termios};
use nix::unistd::dup;

const WAIT: Duration = Duration::from_secs(5);

struct PtyCampaign {
    child: Child,
    master: File,
    slave: OwnedFd,
    before: Termios,
    output: Arc<Mutex<Vec<u8>>>,
}

impl PtyCampaign {
    fn spawn(columns: u16, rows: u16) -> Self {
        let pty = openpty(
            Some(&Winsize {
                ws_row: rows,
                ws_col: columns,
                ws_xpixel: 0,
                ws_ypixel: 0,
            }),
            None,
        )
        .expect("open campaign PTY");
        let before = tcgetattr(&pty.slave).expect("read initial PTY flags");
        let stdin_fd = dup(&pty.slave).expect("duplicate PTY slave for stdin");
        let stdout_fd = dup(&pty.slave).expect("duplicate PTY slave for stdout");
        let stderr_fd = dup(&pty.slave).expect("duplicate PTY slave for stderr");
        let size = format!("{columns}x{rows}");
        let child = Command::new(env!("CARGO_BIN_EXE_dialectic-grid"))
            .args(["--size", &size])
            .env("NO_COLOR", "1")
            .stdin(Stdio::from(stdin_fd))
            .stdout(Stdio::from(stdout_fd))
            .stderr(Stdio::from(stderr_fd))
            .spawn()
            .expect("spawn campaign under real PTY");

        let reader_fd = dup(&pty.master).expect("duplicate PTY master for reader");
        let output = Arc::new(Mutex::new(Vec::new()));
        let reader_output = Arc::clone(&output);
        thread::spawn(move || {
            let mut reader = File::from(reader_fd);
            let mut buffer = [0_u8; 8192];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(count) => reader_output
                        .lock()
                        .expect("campaign PTY output lock")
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
        let raw = tcgetattr(&app.slave).expect("read active PTY flags");
        assert!(!raw.local_flags.contains(LocalFlags::ECHO));
        assert!(!raw.local_flags.contains(LocalFlags::ICANON));
        app
    }

    fn checkpoint(&self) -> usize {
        self.output.lock().expect("campaign PTY output lock").len()
    }

    fn send_and_wait(&mut self, bytes: &[u8], needle: &str) -> String {
        let start = self.checkpoint();
        self.master
            .write_all(bytes)
            .expect("write campaign PTY input");
        self.master.flush().expect("flush campaign PTY input");
        self.wait_for_since(start, needle)
    }

    fn command(&mut self, command: &str, needle: &str) -> String {
        let mut bytes = Vec::with_capacity(command.len() + 2);
        bytes.push(b':');
        bytes.extend_from_slice(command.as_bytes());
        bytes.push(b'\r');
        self.send_and_wait(&bytes, needle)
    }

    fn move_keys(&mut self, keys: &[u8], target: Coord) -> String {
        self.send_and_wait(keys, &format!("POS {:02},{:02} @", target.x, target.y))
    }

    fn wait_for_since(&self, start: usize, needle: &str) -> String {
        let deadline = Instant::now() + WAIT;
        loop {
            let snapshot = self
                .output
                .lock()
                .expect("campaign PTY output lock")
                .clone();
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
                    .take(1200)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>()
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn quit_and_assert_restored(mut self) {
        self.send_and_wait(b"q", "SIGN-OFF: local node closed cleanly.");
        let deadline = Instant::now() + WAIT;
        loop {
            match self.child.try_wait().expect("poll campaign PTY child") {
                Some(status) => {
                    assert!(status.success(), "campaign PTY child exited with {status}");
                    break;
                }
                None if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                None => {
                    let _ = self.child.kill();
                    panic!("campaign PTY child did not exit after q");
                }
            }
        }
        let after = tcgetattr(&self.slave).expect("read restored campaign PTY flags");
        for flag in [LocalFlags::ECHO, LocalFlags::ICANON] {
            assert_eq!(
                after.local_flags.contains(flag),
                self.before.local_flags.contains(flag),
                "terminal flag {flag:?} was not restored"
            );
        }
    }
}

impl Drop for PtyCampaign {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn movement_path(world: &World, start: Coord, goal: Coord) -> Vec<u8> {
    let mut queue = VecDeque::from([start]);
    let mut seen = BTreeSet::from([start]);
    let mut previous: BTreeMap<Coord, (Coord, u8)> = BTreeMap::new();
    let moves = [(0, -1, b'w'), (-1, 0, b'a'), (1, 0, b'd'), (0, 1, b's')];

    while let Some(coord) = queue.pop_front() {
        if coord == goal {
            break;
        }
        for (dx, dy, key) in moves {
            let next = coord.offset(dx, dy);
            if world.is_passable(next) && seen.insert(next) {
                previous.insert(next, (coord, key));
                queue.push_back(next);
            }
        }
    }

    assert!(
        seen.contains(&goal),
        "no canonical route from {start:?} to {goal:?}"
    );
    let mut reversed = Vec::new();
    let mut cursor = goal;
    while cursor != start {
        let (parent, key) = previous[&cursor];
        reversed.push(key);
        cursor = parent;
    }
    reversed.reverse();
    reversed
}

#[test]
fn raw_tty_plays_phase_one_campaign_with_retry_and_restores_terminal() {
    let world = World::starter();
    let registry = Coord::new(6, 4);
    let lab = Coord::new(36, 16);
    let harbor = Coord::new(18, 10);
    let mut app = PtyCampaign::spawn(120, 24);

    let opening = app.command("story", "MAIN STORY:");
    assert!(opening.contains("act1.reach-registry"));

    // Movement remains immediate raw input; no Enter is sent for world traversal.
    let to_registry = movement_path(&world, Coord::new(4, 4), registry);
    app.move_keys(&to_registry, registry);
    app.command("contract access-01", "Universal Access Covenant 01");
    app.command("contract sign access-01", "CONTRACT SIGNED:");

    // Wrong reasoning must be recoverable and must not advance authority.
    app.command("reason signature-consent valid", "ARGUMENT FAIL:");
    let still_blocked = app.command("story", "objective=act1.challenge-signature-consent");
    assert!(still_blocked.contains("events=2"));
    app.command("reason signature-consent invalid", "ARGUMENT PASS:");

    let to_lab = movement_path(&world, registry, lab);
    app.move_keys(&to_lab, lab);
    app.command("verify exception-07", "EVIDENCE VERIFIED:");

    let to_harbor = movement_path(&world, lab, harbor);
    app.move_keys(&to_harbor, harbor);
    app.command("civic present exception-07", "CIVIC DELTA:");
    let complete = app.command("story", "act1.first-contest-complete");
    assert!(complete.contains("events=5"));
    let factions = app.command(
        "factions",
        "faction.harbor-mutual trust=1500 coalition=true",
    );
    assert!(factions.contains("faction.harbor-mutual trust=1500 coalition=true"));

    app.quit_and_assert_restored();
}

#[test]
fn campaign_feedback_remains_readable_in_small_bounded_tty_frame() {
    let mut app = PtyCampaign::spawn(64, 18);
    let story = app.command("story", "MAIN STORY:");
    assert!(story.contains("act=I Contract City"));
    let sites = app.command("story sites", "STORY SITES:");
    assert!(sites.contains("site.contract-registry"));
    let keys = app.send_and_wait(b"?", "KEYS [both]");
    assert!(keys.contains("KEYS [both]"));
    app.quit_and_assert_restored();
}
