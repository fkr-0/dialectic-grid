use std::io::{self, BufRead, IsTerminal, Write};

use crossterm::cursor::MoveTo;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{self, Clear, ClearType};
use dialectic_grid::command::{parse, Command};
use dialectic_grid::game::{help_text, Game};
use dialectic_grid::input::{InputConfig, ENV_KEY_BINDINGS, ENV_KEY_PROFILE};
use dialectic_grid::render::{
    material_catalog, render_with_options, RenderOptions, DEFAULT_COLUMNS, DEFAULT_ROWS,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    if let Err(error) = run() {
        eprintln!("dialectic-grid: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    validate_cli_args(&args)?;
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("dialectic-grid {VERSION}");
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("Dialectic Grid {VERSION} - terminal-native 2D knowledge world");
        println!(
            "cargo run -- [--demo] [--line] [--size COLSxROWS] [--keys wasd|hjkl|both] [--bind DIRECTION=KEYS]"
        );
        println!("DIALECTIC_GRID_SIZE=120x24 also selects a deterministic render size.");
        println!(
            "{ENV_KEY_PROFILE}=both selects the movement profile; {ENV_KEY_BINDINGS}=up=ik,left=ah,down=sj,right=dl overrides directions."
        );
        println!(
            "TTY default: immediate WASD + HJKL movement; ':' enters command mode; '?' shows key help; q quits. --line forces the legacy Enter-delimited protocol."
        );
        println!("{}", help_text());
        println!("MATERIALS: {}", material_catalog());
        return Ok(());
    }

    let (columns, rows) = requested_size(&args).map_err(|error| format!("render size: {error}"))?;
    let input =
        InputConfig::from_process(&args).map_err(|error| format!("input config: {error}"))?;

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
    let mut game = Game::starter();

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
            game.execute(command);
        }
        print!("{}", render_with_options(&game, options));
        return Ok(());
    }

    if interactive_raw {
        return run_raw_mode(&mut game, options, &input).map_err(|error| error.to_string());
    }

    run_line_mode(&mut game, options, stdout_is_terminal).map_err(|error| error.to_string())
}

fn run_line_mode(
    game: &mut Game,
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
            CommandLineRead::Line(line) => match parse(&line) {
                Ok(command) => {
                    if game.execute(command) {
                        println!("SIGN-OFF: local node closed cleanly.");
                        break;
                    }
                }
                Err(error) => game.status = format!("BAD CUT: {error}"),
            },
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

fn run_raw_mode(game: &mut Game, options: RenderOptions, input: &InputConfig) -> io::Result<()> {
    let _raw = RawModeGuard::acquire()?;
    let mut stdout = io::stdout();
    let mut command_entry = CommandEntry::default();
    redraw_raw(&mut stdout, game, options, input, &command_entry)?;

    loop {
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if handle_raw_key(game, input, &mut command_entry, key) {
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
    input: &InputConfig,
    command_entry: &mut CommandEntry,
    key: KeyEvent,
) -> bool {
    if key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'C'))
    {
        return true;
    }

    if command_entry.active {
        return handle_command_entry_key(game, command_entry, key);
    }

    if key.modifiers.contains(KeyModifiers::CONTROL) || key.modifiers.contains(KeyModifiers::ALT) {
        game.status =
            "MODIFIED KEY: Ctrl/Alt combinations are reserved; press ? for movement help.".into();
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
                "KEYS [{}]: {} | ':' command | ? help | q quit | Esc cancel",
                input.profile.key(),
                input.binding_summary()
            );
        }
        KeyCode::Char(key) if key.eq_ignore_ascii_case(&'q') => return true,
        KeyCode::Char(key) => {
            if let Some(command) = input.bindings.command_for(key) {
                game.execute(command);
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

fn handle_command_entry_key(
    game: &mut Game,
    command_entry: &mut CommandEntry,
    key: KeyEvent,
) -> bool {
    if key.modifiers.contains(KeyModifiers::CONTROL) || key.modifiers.contains(KeyModifiers::ALT) {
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
            match parse(&line) {
                Ok(command) => return game.execute(command),
                Err(error) => game.status = format!("BAD CUT: {error}"),
            }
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
        format!(
            "PLAY [{}] {} | :command ?help qquit",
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
            "--demo" | "--line" | "--help" | "-h" | "--version" | "-V"
        ) || arg.starts_with("--size=")
            || arg.starts_with("--keys=")
            || arg.starts_with("--bind=")
        {
            index += 1;
            continue;
        }
        if matches!(arg.as_str(), "--size" | "--keys" | "--bind") {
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
    Ok(())
}

fn requested_size(args: &[String]) -> Result<(usize, usize), String> {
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

    let cli_size = cli_requested.as_deref().map(parse_dimensions).transpose()?;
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

        let valid = ["--demo", "--size", "80x24", "--keys=wasd", "--bind", "up=w"]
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
                &mut entry,
                KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
            ));
        }
        assert!(entry.overflowed);
        assert!(!handle_command_entry_key(
            &mut game,
            &mut entry,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        ));
        assert!(game.status.contains("overlong command discarded"));
    }

    #[test]
    fn terminal_prompt_line_is_clipped_and_padded_to_exact_width() {
        assert_eq!(fit_terminal_line("PLAY [both]", 10), "PLAY [both");
        assert_eq!(fit_terminal_line("q", 4), "q   ");
        assert_eq!(fit_terminal_line("anything", 0), "");
    }
}
