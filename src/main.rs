use std::io::{self, BufRead, IsTerminal, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crossterm::cursor::MoveTo;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{self, Clear, ClearType};
use dialectic_grid::command::{parse, Command};
use dialectic_grid::exploration::validate_session_identity;
use dialectic_grid::game::{help_text, Game};
use dialectic_grid::input::{InputConfig, ENV_KEY_BINDINGS, ENV_KEY_PROFILE};
use dialectic_grid::render::{
    material_catalog, render_with_options, RenderOptions, DEFAULT_COLUMNS, DEFAULT_ROWS,
};
use dialectic_grid::SessionRole;

mod persistence;

use persistence::{SessionJournal, DEFAULT_AUDIT_PATH, DEFAULT_SAVE_PATH};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(unix)]
fn restore_sigpipe_default() {
    // SAFETY: SIGPIPE disposition is process-global and is restored before any
    // worker threads are created. SIG_DFL is the conventional Unix CLI behavior:
    // terminate quietly when a downstream pipeline consumer closes early.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

fn main() {
    #[cfg(unix)]
    restore_sigpipe_default();

    if let Err(error) = run() {
        eprintln!("dialectic-grid: {error}");
        std::process::exit(2);
    }
}

fn audible_event(status: &str) -> bool {
    let upper = status.to_ascii_uppercase();
    [
        "ARCHIVE FIND",
        "CYPHER SESSION",
        "QUEST CLEAR",
        "WORLD DELTA",
        "GOV DELTA",
        "STAGE PASS",
        "DISTRICT TRANSIT",
        "SIGNAL FIND",
        "GATE UNLOCK",
        "HAZARD HIT",
        "HAZARD DESYNC",
        "ROAMING FIND",
        "FIELD GROUND",
    ]
    .iter()
    .any(|needle| upper.contains(needle))
}

fn requested_session(args: &[String]) -> Result<(String, SessionRole), String> {
    let mut identity = None;
    let mut index = 0;
    while index < args.len() {
        if let Some(value) = args[index].strip_prefix("--identity=") {
            if identity.is_some() {
                return Err("--identity may be specified only once".into());
            }
            if value.is_empty() {
                return Err("--identity requires a value".into());
            }
            identity = Some(value.to_string());
        } else if args[index] == "--identity" {
            if identity.is_some() {
                return Err("--identity may be specified only once".into());
            }
            let value = args
                .get(index + 1)
                .ok_or_else(|| "--identity requires a value".to_string())?;
            identity = Some(value.clone());
            index += 1;
        }
        index += 1;
    }
    Ok((
        identity.unwrap_or_else(|| "local-player".into()),
        if args.iter().any(|arg| arg == "--observe") {
            SessionRole::Observer
        } else {
            SessionRole::Player
        },
    ))
}

fn immediate_replay_line(command: &Command) -> Option<&'static str> {
    match command {
        Command::Move(0, -1) => Some("north"),
        Command::Move(0, 1) => Some("south"),
        Command::Move(-1, 0) => Some("west"),
        Command::Move(1, 0) => Some("east"),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HostCommand<'a> {
    Save(&'a str),
    Load(&'a str),
    Journal,
    Audit,
    AuditExport(&'a str),
}

fn parse_host_command(line: &str) -> Option<HostCommand<'_>> {
    let trimmed = line.trim();
    let (head, rest) = trimmed
        .split_once(char::is_whitespace)
        .map_or((trimmed, ""), |(head, rest)| (head, rest.trim()));
    match head.to_ascii_lowercase().as_str() {
        "save" => Some(HostCommand::Save(if rest.is_empty() {
            DEFAULT_SAVE_PATH
        } else {
            rest
        })),
        "load" => Some(HostCommand::Load(if rest.is_empty() {
            DEFAULT_SAVE_PATH
        } else {
            rest
        })),
        "journal" => Some(HostCommand::Journal),
        "audit" | "provenance" if rest.is_empty() => Some(HostCommand::Audit),
        "audit" | "provenance" => {
            let (operation, path) = rest
                .split_once(char::is_whitespace)
                .map_or((rest, ""), |(operation, path)| (operation, path.trim()));
            if operation.eq_ignore_ascii_case("export") {
                Some(HostCommand::AuditExport(if path.is_empty() {
                    DEFAULT_AUDIT_PATH
                } else {
                    path
                }))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn dispatch_line(game: &mut Game, journal: &mut SessionJournal, line: &str) -> bool {
    if let Some(host) = parse_host_command(line) {
        match host {
            HostCommand::Save(path) => match journal.save(Path::new(path)) {
                Ok(()) => {
                    game.status =
                        format!("SESSION SAVED: {} replay commands -> {path}", journal.len());
                }
                Err(error) => game.status = format!("SAVE REJECTED: {error}"),
            },
            HostCommand::Load(path) => {
                match SessionJournal::load(Path::new(path)).and_then(|mut loaded| {
                    let migrated = loaded.needs_provenance_migration();
                    restore_journal(&mut loaded).map(|game| (loaded, game, migrated))
                }) {
                    Ok((loaded, mut restored, migrated)) => {
                        restored.status =
                            format!(
                        "SESSION RESTORED: {} replay commands, {} audited edits{} <- {path}",
                        loaded.len(),
                        loaded.provenance().len(),
                        if migrated { "; legacy v1 provenance migrated" } else { "" }
                    );
                        *game = restored;
                        *journal = loaded;
                    }
                    Err(error) => game.status = format!("LOAD REJECTED: {error}"),
                }
            }
            HostCommand::Journal => {
                game.status = format!(
                    "SESSION JOURNAL: {} commands, {} audited edits; save/load default={DEFAULT_SAVE_PATH}",
                    journal.len(),
                    journal.provenance().len()
                );
            }
            HostCommand::Audit => match journal.provenance().verify() {
                Ok(()) => {
                    game.status = format!(
                        "AUDIT VERIFIED: {} immutable edit records; chain-tip={}",
                        journal.provenance().len(),
                        journal.provenance().chain_tip_hex()
                    );
                }
                Err(error) => game.status = format!("AUDIT REJECTED: {error}"),
            },
            HostCommand::AuditExport(path) => match journal.export_provenance(Path::new(path)) {
                Ok(()) => {
                    game.status = format!(
                        "AUDIT EXPORTED: {} records -> {path}; chain-tip={}",
                        journal.provenance().len(),
                        journal.provenance().chain_tip_hex()
                    );
                }
                Err(error) => game.status = format!("AUDIT EXPORT REJECTED: {error}"),
            },
        }
        return false;
    }

    match parse(line) {
        Ok(command) => execute_recorded(game, journal, line, command),
        Err(error) => {
            game.status = format!("BAD CUT: {error}");
            false
        }
    }
}

fn execute_recorded(
    game: &mut Game,
    journal: &mut SessionJournal,
    replay_line: &str,
    command: Command,
) -> bool {
    if matches!(command, Command::Quit) {
        return game.execute(command);
    }
    if !replay_line.trim().is_empty() {
        if let Err(error) = journal.record(replay_line.trim()) {
            game.status = format!("SESSION JOURNAL FULL: {error}; command not executed");
            return false;
        }
    }
    execute_audited(game, journal, command)
}

fn execute_audited(game: &mut Game, journal: &mut SessionJournal, command: Command) -> bool {
    let before_revision = game.world.revision();
    let terminated = game.execute(command);
    if game.world.revision() != before_revision {
        let event = game
            .events
            .last()
            .expect("an accepted world revision always emits a local edit event");
        journal
            .record_edit(event, unix_time_ms())
            .expect("audited edits remain within the bounded application event budget");
    }
    terminated
}

fn unix_time_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| u64::try_from(duration.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

fn restore_journal(journal: &mut SessionJournal) -> Result<Game, persistence::PersistenceError> {
    let role = if journal.observer() {
        SessionRole::Observer
    } else {
        SessionRole::Player
    };
    let mut game = Game::starter_session(journal.identity(), role).map_err(|_| {
        persistence::PersistenceError::Malformed("saved session identity is invalid")
    })?;
    let migrating_legacy = journal.needs_provenance_migration();
    let migration_timestamp = unix_time_ms();
    let mut audit_index = 0_usize;
    let entries = journal.entries().to_vec();
    for line in &entries {
        let command = parse(line).map_err(|_| {
            persistence::PersistenceError::Malformed(
                "saved command is no longer accepted by this command protocol",
            )
        })?;
        let before_revision = game.world.revision();
        if matches!(command, Command::Quit) || game.execute(command) {
            return Err(persistence::PersistenceError::Malformed(
                "saved command unexpectedly terminates the session",
            ));
        }
        if game.world.revision() != before_revision {
            let event = game
                .events
                .last()
                .ok_or(persistence::PersistenceError::Malformed(
                    "replayed world edit has no event record",
                ))?;
            if migrating_legacy {
                journal.record_edit(event, migration_timestamp)?;
            } else {
                journal
                    .provenance()
                    .validate_event(audit_index, event)
                    .map_err(persistence::PersistenceError::Provenance)?;
            }
            audit_index = audit_index.saturating_add(1);
        }
    }
    if !migrating_legacy && audit_index != journal.provenance().len() {
        return Err(persistence::PersistenceError::AuditCountMismatch {
            expected: journal.provenance().len(),
            actual: audit_index,
        });
    }
    if migrating_legacy {
        journal.complete_legacy_migration();
    }
    Ok(game)
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    validate_cli_args(&args)?;
    if args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--help" | "-h" | "--version" | "-V"))
    {
        validate_immediate_exit_values(&args)?;
    }
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("dialectic-grid {VERSION}");
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("Dialectic Grid {VERSION} - terminal-native 2D knowledge world");
        println!(
            "cargo run -- [--demo] [--line] [--observe] [--identity ID] [--size COLSxROWS] [--keys wasd|hjkl|both] [--bind DIRECTION=KEYS]"
        );
        println!("DIALECTIC_GRID_SIZE=120x24 also selects a deterministic render size.");
        println!(
            "{ENV_KEY_PROFILE}=both selects the movement profile; {ENV_KEY_BINDINGS}=up=ik,left=ah,down=sj,right=dl overrides directions."
        );
        println!(
            "TTY default: immediate WASD + HJKL movement; ':' enters command mode; '?' shows key help; q quits. --line forces the legacy Enter-delimited protocol."
        );
        println!(
            "SESSION: save [path] / load [path] persist the deterministic command journal and SHA-256 edit provenance; default path is {DEFAULT_SAVE_PATH}."
        );
        println!(
            "AUDIT: audit verifies the append-only edit chain; audit export [path] writes immutable JSONL (default {DEFAULT_AUDIT_PATH}) and refuses overwrite."
        );
        println!(
            "IDENTITY: --identity ID selects the local governance/session identity; --observe starts a read-only spectator that may move its viewpoint."
        );
        println!("{}", help_text());
        println!("MATERIALS: {}", material_catalog());
        return Ok(());
    }

    let (columns, rows) = requested_size(&args).map_err(|error| format!("render size: {error}"))?;
    let input =
        InputConfig::from_process(&args).map_err(|error| format!("input config: {error}"))?;
    let (identity, session_role) = requested_session(&args)?;

    let stdin_is_terminal = io::stdin().is_terminal();
    let stdout_is_terminal = io::stdout().is_terminal();
    let ansi = stdout_is_terminal && std::env::var_os("NO_COLOR").is_none();
    let demo = args.iter().any(|arg| arg == "--demo");
    let force_line = args.iter().any(|arg| arg == "--line");
    let interactive_raw = stdin_is_terminal && stdout_is_terminal && !force_line && !demo;
    let frame_rows = if stdout_is_terminal && !demo {
        rows.saturating_sub(1)
    } else {
        rows
    };
    let options = RenderOptions::new(columns, frame_rows, ansi);
    let mut game = Game::starter_session(&identity, session_role)
        .map_err(|error| format!("session identity: {error}"))?;
    let mut journal = SessionJournal::new(&identity, session_role == SessionRole::Observer)
        .map_err(|error| format!("session journal: {error}"))?;

    if demo {
        for command in [
            Command::Builder(Some(true)),
            Command::SelectMaterial("ink-wall".into()),
            Command::Line(
                dialectic_grid::Coord::new(5, 12),
                dialectic_grid::Coord::new(9, 12),
            ),
            Command::SelectMaterial("neon-grid".into()),
            Command::Put(dialectic_grid::Coord::new(7, 13)),
        ] {
            execute_audited(&mut game, &mut journal, command);
        }
        print!("{}", render_with_options(&game, options));
        return Ok(());
    }

    if interactive_raw {
        return run_raw_mode(&mut game, &mut journal, options, &input)
            .map_err(|error| error.to_string());
    }

    run_line_mode(&mut game, &mut journal, options, stdout_is_terminal)
        .map_err(|error| error.to_string())
}

fn run_line_mode(
    game: &mut Game,
    journal: &mut SessionJournal,
    options: RenderOptions,
    stdout_is_terminal: bool,
) -> io::Result<()> {
    print!("{}", render_with_options(game, options));
    if stdout_is_terminal && options.rows > 0 {
        println!();
    }
    let stdin = io::stdin();
    let mut stdin = stdin.lock();
    let mut stdout = io::stdout();
    loop {
        if stdout_is_terminal {
            print!("GRID> ");
            stdout.flush()?;
        }

        match read_bounded_command_line(&mut stdin)? {
            CommandLineRead::Eof => break,
            CommandLineRead::TooLong => {
                game.status = format!(
                    "COMMAND LIMIT: maximum {COMMAND_BUFFER_LIMIT} bytes; overlong line discarded."
                );
            }
            CommandLineRead::InvalidUtf8 => {
                game.status = "BAD CUT: command input must be valid UTF-8.".into();
            }
            CommandLineRead::Line(line) => {
                if dispatch_line(game, journal, &line) {
                    println!("SIGN-OFF: local node closed cleanly.");
                    break;
                }
            }
        }
        print!("{}", render_with_options(game, options));
        if stdout_is_terminal && options.rows > 0 {
            println!();
        }
    }
    Ok(())
}

const COMMAND_BUFFER_LIMIT: usize = 256;

#[derive(Debug, PartialEq, Eq)]
enum CommandLineRead {
    Eof,
    Line(String),
    TooLong,
    InvalidUtf8,
}

fn read_bounded_command_line<R: BufRead>(reader: &mut R) -> io::Result<CommandLineRead> {
    let mut captured = Vec::with_capacity(COMMAND_BUFFER_LIMIT + 1);
    let mut discarded = false;
    let mut read_any = false;

    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            if !read_any {
                return Ok(CommandLineRead::Eof);
            }
            break;
        }
        read_any = true;

        let newline = available.iter().position(|byte| *byte == b'\n');
        let content_end = newline.unwrap_or(available.len());
        let content = &available[..content_end];
        let remaining = (COMMAND_BUFFER_LIMIT + 1).saturating_sub(captured.len());
        let keep = remaining.min(content.len());
        captured.extend_from_slice(&content[..keep]);
        discarded |= keep < content.len();

        let consumed = newline.map_or(available.len(), |index| index + 1);
        reader.consume(consumed);
        if newline.is_some() {
            break;
        }
    }

    if captured.last() == Some(&b'\r') {
        captured.pop();
    }
    if discarded || captured.len() > COMMAND_BUFFER_LIMIT {
        return Ok(CommandLineRead::TooLong);
    }
    match String::from_utf8(captured) {
        Ok(line) => Ok(CommandLineRead::Line(line)),
        Err(_) => Ok(CommandLineRead::InvalidUtf8),
    }
}

struct RawModeGuard;

impl RawModeGuard {
    fn acquire() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}

#[derive(Default)]
struct CommandEntry {
    active: bool,
    buffer: String,
    overflowed: bool,
}

fn run_raw_mode(
    game: &mut Game,
    journal: &mut SessionJournal,
    options: RenderOptions,
    input: &InputConfig,
) -> io::Result<()> {
    let _raw = RawModeGuard::acquire()?;
    let mut stdout = io::stdout();
    let mut command_entry = CommandEntry::default();
    redraw_raw(&mut stdout, game, options, input, &command_entry)?;

    loop {
        let Event::Key(key) = event::read()? else {
            continue;
        };
        let prior_status = game.status.clone();
        let quitting = handle_raw_key(game, journal, input, &mut command_entry, key);
        if !quitting && game.status != prior_status && audible_event(&game.status) {
            write!(stdout, "\x07")?;
        }
        if quitting {
            execute!(stdout, MoveTo(0, options.rows as u16))?;
            write!(
                stdout,
                "{}",
                fit_terminal_line("SIGN-OFF: local node closed cleanly.", options.columns)
            )?;
            stdout.flush()?;
            break;
        }
        redraw_raw(&mut stdout, game, options, input, &command_entry)?;
    }
    Ok(())
}

fn handle_raw_key(
    game: &mut Game,
    journal: &mut SessionJournal,
    input: &InputConfig,
    command_entry: &mut CommandEntry,
    key: KeyEvent,
) -> bool {
    if key.kind == KeyEventKind::Release {
        return false;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'C'))
    {
        return true;
    }

    if command_entry.active {
        return handle_command_entry_key(game, journal, command_entry, key);
    }

    if has_reserved_modifier(key.modifiers) {
        game.status =
            "MODIFIED KEY: non-Shift modifiers are reserved; press ? for movement help.".into();
        return false;
    }

    match key.code {
        KeyCode::Char(':') => {
            command_entry.active = true;
            command_entry.buffer.clear();
            command_entry.overflowed = false;
            game.status =
                "COMMAND ENTRY: type an existing command; Enter runs it, Esc cancels.".into();
        }
        KeyCode::Char('?') => {
            game.status = format!(
                "KEYS [{}]: {} | :save :load",
                input.profile.key(),
                input.binding_summary()
            );
        }
        KeyCode::Char(key) if key.eq_ignore_ascii_case(&'q') => return true,
        KeyCode::Char(key) => {
            if let Some(command) = input.bindings.command_for(key) {
                if let Some(replay_line) = immediate_replay_line(&command) {
                    execute_recorded(game, journal, replay_line, command);
                } else {
                    game.status =
                        "INPUT CONFIG ERROR: immediate command has no replay form.".into();
                }
            } else {
                game.status =
                    format!("UNBOUND KEY: '{key}'; press ? for movement help or : for commands.");
            }
        }
        KeyCode::Esc => {
            game.status = "KEYS: press ? for movement help or : for command entry.".into();
        }
        _ => {
            game.status = "UNBOUND KEY: press ? for movement help or : for commands.".into();
        }
    }
    false
}

fn has_reserved_modifier(modifiers: KeyModifiers) -> bool {
    modifiers.intersects(
        KeyModifiers::CONTROL
            | KeyModifiers::ALT
            | KeyModifiers::SUPER
            | KeyModifiers::HYPER
            | KeyModifiers::META,
    )
}

fn handle_command_entry_key(
    game: &mut Game,
    journal: &mut SessionJournal,
    command_entry: &mut CommandEntry,
    key: KeyEvent,
) -> bool {
    if has_reserved_modifier(key.modifiers) {
        game.status = "COMMAND ENTRY: modified keys are not accepted; Esc cancels.".into();
        return false;
    }

    match key.code {
        KeyCode::Esc => {
            command_entry.active = false;
            command_entry.buffer.clear();
            command_entry.overflowed = false;
            game.status = "COMMAND CANCELLED: immediate movement restored.".into();
        }
        KeyCode::Enter => {
            command_entry.active = false;
            let line = std::mem::take(&mut command_entry.buffer);
            if command_entry.overflowed {
                command_entry.overflowed = false;
                game.status = format!(
                    "COMMAND LIMIT: maximum {COMMAND_BUFFER_LIMIT} bytes; overlong command discarded."
                );
                return false;
            }
            return dispatch_line(game, journal, &line);
        }
        KeyCode::Backspace => {
            if !command_entry.overflowed {
                command_entry.buffer.pop();
            }
        }
        KeyCode::Char(character) if character.is_ascii() && !character.is_ascii_control() => {
            if command_entry.overflowed {
                game.status = format!("COMMAND LIMIT: maximum {COMMAND_BUFFER_LIMIT} bytes.");
            } else if command_entry.buffer.len() < COMMAND_BUFFER_LIMIT {
                command_entry.buffer.push(character);
            } else {
                command_entry.overflowed = true;
                game.status = format!("COMMAND LIMIT: maximum {COMMAND_BUFFER_LIMIT} bytes.");
            }
        }
        _ => {}
    }
    false
}

fn redraw_raw(
    stdout: &mut io::Stdout,
    game: &Game,
    options: RenderOptions,
    input: &InputConfig,
    command_entry: &CommandEntry,
) -> io::Result<()> {
    execute!(stdout, MoveTo(0, 0), Clear(ClearType::All))?;
    write!(stdout, "{}", render_with_options(game, options))?;
    execute!(stdout, MoveTo(0, options.rows as u16))?;
    let bottom = if command_entry.active {
        format!(":{}", command_entry.buffer)
    } else {
        let role = if game.session_role == SessionRole::Observer {
            "OBSERVE"
        } else {
            "PLAY"
        };
        format!(
            "{role} [{}] {} | :command ?help qquit",
            input.profile.key(),
            input.binding_summary()
        )
    };
    write!(stdout, "{}", fit_terminal_line(&bottom, options.columns))?;
    stdout.flush()
}

fn fit_terminal_line(value: &str, width: usize) -> String {
    let mut line = value.chars().take(width).collect::<String>();
    let visible = line.chars().count();
    if visible < width {
        line.push_str(&" ".repeat(width - visible));
    }
    line
}

fn validate_cli_args(args: &[String]) -> Result<(), String> {
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if matches!(
            arg.as_str(),
            "--demo" | "--line" | "--observe" | "--help" | "-h" | "--version" | "-V"
        ) || arg.starts_with("--size=")
            || arg.starts_with("--keys=")
            || arg.starts_with("--bind=")
            || arg.starts_with("--identity=")
        {
            index += 1;
            continue;
        }
        if matches!(arg.as_str(), "--size" | "--keys" | "--bind" | "--identity") {
            if args
                .get(index + 1)
                .is_none_or(|value| value.starts_with('-'))
            {
                return Err(format!("{arg} requires a value"));
            }
            index += 2;
            continue;
        }
        return Err(format!(
            "unknown argument '{arg}'; use --help for supported options"
        ));
    }
    if args.iter().any(|arg| arg == "--demo") && args.iter().any(|arg| arg == "--line") {
        return Err("--demo and --line select incompatible execution modes".into());
    }
    for (canonical, aliases) in [
        ("--demo", &["--demo"][..]),
        ("--line", &["--line"][..]),
        ("--observe", &["--observe"][..]),
        ("--help", &["--help", "-h"][..]),
        ("--version", &["--version", "-V"][..]),
    ] {
        let count = args
            .iter()
            .filter(|arg| aliases.contains(&arg.as_str()))
            .count();
        if count > 1 {
            return Err(format!("{canonical} may be specified only once"));
        }
    }
    let help_requested = args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--help" | "-h"));
    let version_requested = args
        .iter()
        .any(|arg| matches!(arg.as_str(), "--version" | "-V"));
    if help_requested && version_requested {
        return Err("--help and --version are mutually exclusive".into());
    }
    Ok(())
}

fn requested_cli_size(args: &[String]) -> Result<Option<(usize, usize)>, String> {
    let mut cli_requested = None;
    let mut cli_size_seen = false;
    let mut index = 0;
    while index < args.len() {
        if let Some(value) = args[index].strip_prefix("--size=") {
            if cli_size_seen {
                return Err("--size may be specified only once".into());
            }
            cli_size_seen = true;
            cli_requested = Some(value.to_string());
        } else if args[index] == "--size" {
            if cli_size_seen {
                return Err("--size may be specified only once".into());
            }
            let value = args
                .get(index + 1)
                .ok_or_else(|| "--size requires COLSxROWS".to_string())?;
            cli_size_seen = true;
            cli_requested = Some(value.clone());
            index += 1;
        }
        index += 1;
    }

    cli_requested.as_deref().map(parse_dimensions).transpose()
}

fn validate_immediate_exit_values(args: &[String]) -> Result<(), String> {
    requested_cli_size(args).map_err(|error| format!("render size: {error}"))?;
    InputConfig::resolve(args, None, None).map_err(|error| format!("input config: {error}"))?;
    let (identity, _) = requested_session(args)?;
    validate_session_identity(&identity).map_err(|error| format!("session identity: {error}"))?;
    Ok(())
}

fn requested_size(args: &[String]) -> Result<(usize, usize), String> {
    let cli_size = requested_cli_size(args)?;

    let env_size = match std::env::var("DIALECTIC_GRID_SIZE") {
        Ok(value) => Some(
            parse_dimensions(&value).map_err(|error| format!("DIALECTIC_GRID_SIZE: {error}"))?,
        ),
        Err(std::env::VarError::NotPresent) => None,
        Err(std::env::VarError::NotUnicode(_)) => {
            return Err("DIALECTIC_GRID_SIZE must contain valid UTF-8 text".into());
        }
    };
    Ok(cli_size
        .or(env_size)
        .unwrap_or((DEFAULT_COLUMNS, DEFAULT_ROWS)))
}

fn parse_dimensions(value: &str) -> Result<(usize, usize), String> {
    let (columns, rows) = value
        .split_once(['x', 'X'])
        .ok_or_else(|| format!("expected COLSxROWS, got '{value}'"))?;
    let columns = columns
        .parse::<usize>()
        .map_err(|_| format!("invalid column count '{columns}'"))?;
    let rows = rows
        .parse::<usize>()
        .map_err(|_| format!("invalid row count '{rows}'"))?;
    if !(1..=500).contains(&columns) || !(1..=200).contains(&rows) {
        return Err("columns must be 1..=500 and rows must be 1..=200".into());
    }
    Ok((columns, rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bounded_terminal_dimensions() {
        assert_eq!(parse_dimensions("80x24").unwrap(), (80, 24));
        assert_eq!(parse_dimensions("120X30").unwrap(), (120, 30));
        assert!(parse_dimensions("80").is_err());
        assert!(parse_dimensions("0x24").is_err());
        assert!(parse_dimensions("999x24").is_err());
    }

    #[test]
    fn cli_rejects_unknown_flags_and_positional_arguments() {
        for values in [["--szie=80x24"], ["mystery"]] {
            let args = values.into_iter().map(str::to_string).collect::<Vec<_>>();
            assert!(validate_cli_args(&args)
                .unwrap_err()
                .contains("unknown argument"));
        }

        let missing_value = ["--bind"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        assert_eq!(
            validate_cli_args(&missing_value).unwrap_err(),
            "--bind requires a value"
        );

        let valid = [
            "--demo",
            "--size",
            "80x24",
            "--keys=wasd",
            "--bind",
            "up=w",
            "--identity=flo_01",
            "--observe",
        ]
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
        assert_eq!(validate_cli_args(&valid), Ok(()));

        let hidden_unknown = ["--help", "--typo"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        assert!(validate_cli_args(&hidden_unknown)
            .unwrap_err()
            .contains("unknown argument"));

        let flag_as_value = ["--keys", "--demo"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        assert_eq!(
            validate_cli_args(&flag_as_value).unwrap_err(),
            "--keys requires a value"
        );
    }

    #[test]
    fn repeated_cli_size_is_rejected_instead_of_silently_using_the_last_value() {
        let args = ["--size=80x24", "--size", "120x30"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        assert_eq!(
            requested_size(&args).unwrap_err(),
            "--size may be specified only once"
        );
    }

    #[test]
    fn immediate_exit_validation_rejects_malformed_known_cli_values() {
        for values in [
            vec!["--help", "--size", "not-a-size"],
            vec!["--help", "--keys", "not-a-profile"],
            vec!["--version", "--bind", "up="],
            vec!["--help", "--identity", "bad identity"],
        ] {
            let args = values.into_iter().map(str::to_string).collect::<Vec<_>>();
            assert!(validate_immediate_exit_values(&args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn duplicate_switches_and_conflicting_immediate_actions_are_rejected() {
        for (values, expected) in [
            (
                vec!["--demo", "--demo"],
                "--demo may be specified only once",
            ),
            (
                vec!["--observe", "--observe"],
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
            let args = values.into_iter().map(str::to_string).collect::<Vec<_>>();
            assert_eq!(validate_cli_args(&args).unwrap_err(), expected);
        }
    }

    #[test]
    fn demo_and_line_modes_are_mutually_exclusive() {
        let args = ["--demo", "--line"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        assert_eq!(
            validate_cli_args(&args).unwrap_err(),
            "--demo and --line select incompatible execution modes"
        );
    }

    #[test]
    fn bounded_line_reader_discards_the_whole_overlong_command() {
        let mut bytes = vec![b'x'; COMMAND_BUFFER_LIMIT + 40];
        bytes.extend_from_slice(b"\nstory\r\n");
        let mut input = io::Cursor::new(bytes);

        assert_eq!(
            read_bounded_command_line(&mut input).unwrap(),
            CommandLineRead::TooLong
        );
        assert_eq!(
            read_bounded_command_line(&mut input).unwrap(),
            CommandLineRead::Line("story".into())
        );
        assert_eq!(
            read_bounded_command_line(&mut input).unwrap(),
            CommandLineRead::Eof
        );
    }

    #[test]
    fn raw_command_overflow_never_executes_the_truncated_prefix() {
        let mut game = Game::starter();
        let mut journal = SessionJournal::default();
        let mut entry = CommandEntry {
            active: true,
            ..CommandEntry::default()
        };
        for character in std::iter::once('q')
            .chain(std::iter::repeat_n(' ', COMMAND_BUFFER_LIMIT - 1))
            .chain(std::iter::once('x'))
        {
            assert!(!handle_command_entry_key(
                &mut game,
                &mut journal,
                &mut entry,
                KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
            ));
        }
        assert!(entry.overflowed);
        assert!(!handle_command_entry_key(
            &mut game,
            &mut journal,
            &mut entry,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        ));
        assert!(game.status.contains("overlong command discarded"));
    }

    #[test]
    fn raw_input_ignores_release_events_and_rejects_extended_modifiers() {
        let input = InputConfig::resolve(&[], None, None).unwrap();
        let mut game = Game::starter();
        let mut journal = SessionJournal::default();
        let mut entry = CommandEntry::default();
        let start = game.player.pos;

        for code in [KeyCode::Char('d'), KeyCode::Char('q')] {
            assert!(!handle_raw_key(
                &mut game,
                &mut journal,
                &input,
                &mut entry,
                KeyEvent::new_with_kind(code, KeyModifiers::NONE, KeyEventKind::Release),
            ));
            assert_eq!(game.player.pos, start);
        }

        for modifier in [KeyModifiers::SUPER, KeyModifiers::HYPER, KeyModifiers::META] {
            assert!(!handle_raw_key(
                &mut game,
                &mut journal,
                &input,
                &mut entry,
                KeyEvent::new(KeyCode::Char('d'), modifier),
            ));
            assert_eq!(game.player.pos, start);
            assert!(game.status.contains("MODIFIED KEY:"));
        }

        assert!(!handle_raw_key(
            &mut game,
            &mut journal,
            &input,
            &mut entry,
            KeyEvent::new_with_kind(KeyCode::Char('d'), KeyModifiers::NONE, KeyEventKind::Repeat,),
        ));
        assert_ne!(game.player.pos, start);
    }

    #[test]
    fn host_persistence_commands_are_kept_outside_the_game_command_protocol() {
        assert_eq!(
            parse_host_command("save"),
            Some(HostCommand::Save(DEFAULT_SAVE_PATH))
        );
        assert_eq!(
            parse_host_command("load /tmp/dialectic-grid.save"),
            Some(HostCommand::Load("/tmp/dialectic-grid.save"))
        );
        assert_eq!(parse_host_command("journal"), Some(HostCommand::Journal));
        assert_eq!(parse_host_command("audit"), Some(HostCommand::Audit));
        assert_eq!(
            parse_host_command("audit export"),
            Some(HostCommand::AuditExport(DEFAULT_AUDIT_PATH))
        );
        assert_eq!(
            parse_host_command("provenance export /tmp/audit trail.jsonl"),
            Some(HostCommand::AuditExport("/tmp/audit trail.jsonl"))
        );
        assert_eq!(parse_host_command("session"), None);
        assert_eq!(parse("session").unwrap(), Command::SessionInfo);
        assert!(parse("save").is_err());
        assert!(parse("load").is_err());
    }

    #[test]
    fn cli_session_identity_and_observer_mode_are_explicit_and_bounded() {
        let args = ["--identity", "spectator_7", "--observe"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        assert_eq!(
            requested_session(&args).unwrap(),
            ("spectator_7".into(), SessionRole::Observer)
        );

        let repeated = ["--identity=a", "--identity=b"]
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        assert_eq!(
            requested_session(&repeated).unwrap_err(),
            "--identity may be specified only once"
        );
    }

    #[test]
    fn deterministic_session_replay_restores_world_and_player_state() {
        let mut journal = SessionJournal::new("flo_01", true).unwrap();
        for line in ["east", "east", "build on", "put 7 4"] {
            journal.record(line).unwrap();
        }

        let restored = restore_journal(&mut journal).unwrap();
        assert_eq!(restored.player.pos, dialectic_grid::Coord::new(6, 4));
        assert_eq!(restored.player.id, "flo_01");
        assert_eq!(restored.session_role, SessionRole::Observer);
        // Observer replay remains read-only, so build commands are rejected deterministically.
        assert_eq!(restored.world.revision(), 0);
    }

    #[test]
    fn deterministic_session_replay_restores_roaming_encounter_claims() {
        let encounter =
            dialectic_grid::roaming_encounter(dialectic_grid::world::DistrictId::CypherYard, 1);
        let base_route_ticks = u64::try_from(encounter.coord.x + 3).unwrap();
        let mut target_tick = base_route_ticks.max(dialectic_grid::AMBIENT_CYCLE_TICKS);
        if (target_tick - base_route_ticks) % 2 != 0 {
            target_tick += 1;
        }
        assert!(target_tick < dialectic_grid::AMBIENT_CYCLE_TICKS * 2);
        let prelude_pairs = (target_tick - base_route_ticks) / 2;

        let mut journal = SessionJournal::new("runner_01", false).unwrap();
        for _ in 0..prelude_pairs {
            journal.record("east").unwrap();
            journal.record("west").unwrap();
        }
        for _ in 0..6 {
            journal.record("south").unwrap();
        }
        for _ in 0..11 {
            journal.record("east").unwrap();
        }
        journal.record("south").unwrap();
        for _ in 15..encounter.coord.x {
            journal.record("east").unwrap();
        }
        journal.record("visit").unwrap();

        let restored = restore_journal(&mut journal).unwrap();
        assert_eq!(restored.player.pos, encounter.coord);
        assert_eq!(restored.exploration.cycle(), 1);
        assert_eq!(restored.exploration.field_notes(), 1);
        assert!(restored
            .exploration
            .encounter_claimed(dialectic_grid::world::DistrictId::CypherYard));
    }

    #[test]
    fn terminal_prompt_line_is_clipped_and_padded_to_exact_width() {
        assert_eq!(fit_terminal_line("PLAY [both]", 10), "PLAY [both");
        assert_eq!(fit_terminal_line("q", 4), "q   ");
        assert_eq!(fit_terminal_line("anything", 0), "");
    }

    #[test]
    fn terminal_bell_is_reserved_for_meaningful_progress_events() {
        for event in [
            "ARCHIVE FIND: Absurdist Steps",
            "CYPHER SESSION @ Breakbeat Commons",
            "QUEST CLEAR: RSA",
            "WORLD DELTA: rev 2",
            "GOV DELTA: accepted",
            "HAZARD HIT: West Static Shelf",
            "HAZARD DESYNC: Mid Feedback Plate",
            "ROAMING FIND: Cipher Courier",
            "FIELD GROUND: Afterimage Terminal",
        ] {
            assert!(audible_event(event), "missing cue for {event}");
        }
        assert!(!audible_event("MAP CHECK: world state is current."));
        assert!(!audible_event("OBSERVER LOCK: read-only"));
    }
}
