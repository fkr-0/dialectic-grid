use std::collections::BTreeSet;

use crate::command::Command;

pub const ENV_KEY_PROFILE: &str = "DIALECTIC_GRID_KEYS";
pub const ENV_KEY_BINDINGS: &str = "DIALECTIC_GRID_BINDINGS";
pub const MAX_KEYS_PER_DIRECTION: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Direction {
    Up,
    Left,
    Down,
    Right,
}

fn read_process_env(name: &str) -> Result<Option<String>, String> {
    match std::env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err(format!("{name} must contain valid UTF-8 text"))
        }
    }
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::Up, Self::Left, Self::Down, Self::Right];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Left => "left",
            Self::Down => "down",
            Self::Right => "right",
        }
    }

    pub const fn command(self) -> Command {
        match self {
            Self::Up => Command::Move(0, -1),
            Self::Left => Command::Move(-1, 0),
            Self::Down => Command::Move(0, 1),
            Self::Right => Command::Move(1, 0),
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "up" | "north" => Some(Self::Up),
            "left" | "west" => Some(Self::Left),
            "down" | "south" => Some(Self::Down),
            "right" | "east" => Some(Self::Right),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyProfile {
    Wasd,
    Hjkl,
    #[default]
    Both,
}

impl KeyProfile {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Wasd => "wasd",
            Self::Hjkl => "hjkl",
            Self::Both => "both",
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "wasd" => Ok(Self::Wasd),
            "hjkl" => Ok(Self::Hjkl),
            "both" => Ok(Self::Both),
            _ => Err(format!(
                "unknown key profile '{value}'; expected wasd, hjkl, or both"
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovementBindings {
    entries: Vec<(char, Direction)>,
}

impl MovementBindings {
    pub fn from_profile(profile: KeyProfile) -> Self {
        let entries = match profile {
            KeyProfile::Wasd => vec![
                ('w', Direction::Up),
                ('a', Direction::Left),
                ('s', Direction::Down),
                ('d', Direction::Right),
            ],
            KeyProfile::Hjkl => vec![
                ('k', Direction::Up),
                ('h', Direction::Left),
                ('j', Direction::Down),
                ('l', Direction::Right),
            ],
            KeyProfile::Both => vec![
                ('w', Direction::Up),
                ('k', Direction::Up),
                ('a', Direction::Left),
                ('h', Direction::Left),
                ('s', Direction::Down),
                ('j', Direction::Down),
                ('d', Direction::Right),
                ('l', Direction::Right),
            ],
        };
        Self { entries }
    }

    pub fn direction_for(&self, key: char) -> Option<Direction> {
        let key = normalize_key(key)?;
        self.entries
            .iter()
            .find_map(|(candidate, direction)| (*candidate == key).then_some(*direction))
    }

    pub fn command_for(&self, key: char) -> Option<Command> {
        self.direction_for(key).map(Direction::command)
    }

    pub fn keys_for(&self, direction: Direction) -> String {
        self.entries
            .iter()
            .filter_map(|(key, candidate)| (*candidate == direction).then_some(*key))
            .collect()
    }

    fn override_direction(&mut self, direction: Direction, keys: &[char]) -> Result<(), String> {
        if keys.is_empty() {
            return Err(format!(
                "{} binding must contain at least one key",
                direction.key()
            ));
        }
        if keys.len() > MAX_KEYS_PER_DIRECTION {
            return Err(format!(
                "{} binding has {} keys; maximum is {MAX_KEYS_PER_DIRECTION}",
                direction.key(),
                keys.len()
            ));
        }

        let mut normalized = Vec::with_capacity(keys.len());
        for key in keys {
            let key = validate_binding_key(*key)?;
            if normalized.contains(&key) {
                return Err(format!(
                    "duplicate key '{key}' inside {} binding",
                    direction.key()
                ));
            }
            normalized.push(key);
        }

        self.entries
            .retain(|(_, candidate)| *candidate != direction);
        for key in normalized {
            if let Some((_, other_direction)) = self.entries.iter().find(|(other, _)| *other == key)
            {
                return Err(format!(
                    "ambiguous key '{key}' maps to both {} and {}",
                    other_direction.key(),
                    direction.key()
                ));
            }
            self.entries.push((key, direction));
        }
        Ok(())
    }

    fn validate_complete(&self) -> Result<(), String> {
        for direction in Direction::ALL {
            if !self
                .entries
                .iter()
                .any(|(_, candidate)| *candidate == direction)
            {
                return Err(format!("{} has no movement binding", direction.key()));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputConfig {
    pub profile: KeyProfile,
    pub bindings: MovementBindings,
}

impl InputConfig {
    pub fn resolve(
        args: &[String],
        env_profile: Option<&str>,
        env_bindings: Option<&str>,
    ) -> Result<Self, String> {
        let env_profile = env_profile.map(KeyProfile::parse).transpose()?;
        let mut profile = env_profile.unwrap_or_default();
        let mut bindings = MovementBindings::from_profile(profile);

        if let Some(spec) = env_bindings {
            apply_override_spec(&mut bindings, spec, ',')?;
        }

        let cli = parse_cli_input_args(args)?;
        if let Some(cli_profile) = cli.profile {
            // A CLI profile is an explicit reset. It intentionally discards environment
            // direction overrides before CLI overrides are applied, so `--keys wasd`
            // can never inherit an unexpected HJKL/custom movement key from the shell.
            profile = cli_profile;
            bindings = MovementBindings::from_profile(profile);
        }
        apply_overrides(&mut bindings, &cli.overrides)?;
        bindings.validate_complete()?;
        Ok(Self { profile, bindings })
    }

    pub fn from_process(args: &[String]) -> Result<Self, String> {
        let env_profile = read_process_env(ENV_KEY_PROFILE)?;
        let env_bindings = read_process_env(ENV_KEY_BINDINGS)?;
        Self::resolve(args, env_profile.as_deref(), env_bindings.as_deref())
    }

    pub fn binding_summary(&self) -> String {
        Direction::ALL
            .iter()
            .map(|direction| format!("{}={}", direction.key(), self.bindings.keys_for(*direction)))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Debug)]
struct CliInputArgs {
    profile: Option<KeyProfile>,
    overrides: Vec<String>,
}

fn parse_cli_input_args(args: &[String]) -> Result<CliInputArgs, String> {
    let mut profile = None;
    let mut overrides = Vec::new();
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if let Some(value) = arg.strip_prefix("--keys=") {
            if profile.is_some() {
                return Err("--keys may be specified only once".into());
            }
            profile = Some(KeyProfile::parse(value)?);
        } else if arg == "--keys" {
            if profile.is_some() {
                return Err("--keys may be specified only once".into());
            }
            let value = args
                .get(index + 1)
                .ok_or_else(|| "--keys requires wasd, hjkl, or both".to_string())?;
            profile = Some(KeyProfile::parse(value)?);
            index += 1;
        } else if let Some(value) = arg.strip_prefix("--bind=") {
            overrides.push(value.to_string());
        } else if arg == "--bind" {
            let value = args
                .get(index + 1)
                .ok_or_else(|| "--bind requires DIRECTION=KEYS".to_string())?;
            overrides.push(value.clone());
            index += 1;
        }
        index += 1;
    }
    Ok(CliInputArgs { profile, overrides })
}

fn apply_override_spec(
    bindings: &mut MovementBindings,
    spec: &str,
    separator: char,
) -> Result<(), String> {
    let entries = spec.split(separator).map(str::trim).collect::<Vec<_>>();
    if entries.iter().any(|entry| entry.is_empty()) {
        return Err("movement binding override list contains an empty entry".into());
    }
    let overrides = entries.into_iter().map(str::to_string).collect::<Vec<_>>();
    apply_overrides(bindings, &overrides)
}

fn apply_overrides(bindings: &mut MovementBindings, overrides: &[String]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for override_spec in overrides {
        let (direction, keys) = parse_override(override_spec)?;
        if !seen.insert(direction) {
            return Err(format!(
                "ambiguous repeated {} override in the same configuration layer",
                direction.key()
            ));
        }
        bindings.override_direction(direction, &keys)?;
    }
    Ok(())
}

fn parse_override(value: &str) -> Result<(Direction, Vec<char>), String> {
    let (direction, keys) = value
        .split_once('=')
        .ok_or_else(|| format!("invalid binding '{value}'; expected DIRECTION=KEYS"))?;
    let direction = Direction::parse(direction)
        .ok_or_else(|| format!("unknown movement direction '{direction}'"))?;
    let keys = keys.trim().chars().collect::<Vec<_>>();
    if keys.is_empty() {
        return Err(format!("{} binding must not be empty", direction.key()));
    }
    Ok((direction, keys))
}

fn normalize_key(key: char) -> Option<char> {
    key.is_ascii().then(|| key.to_ascii_lowercase())
}

fn validate_binding_key(key: char) -> Result<char, String> {
    let Some(key) = normalize_key(key) else {
        return Err("movement keys must be ASCII alphanumeric characters".into());
    };
    if !key.is_ascii_alphanumeric() {
        return Err(format!(
            "movement key '{key}' is not ASCII alphanumeric; control/punctuation keys are reserved"
        ));
    }
    if matches!(key, 'q') {
        return Err("movement key 'q' is reserved for interactive quit".into());
    }
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn default_profile_accepts_wasd_and_hjkl_case_insensitively() {
        let config = InputConfig::resolve(&[], None, None).unwrap();
        assert_eq!(config.profile, KeyProfile::Both);
        for key in ['w', 'W', 'k', 'K'] {
            assert_eq!(config.bindings.direction_for(key), Some(Direction::Up));
        }
        assert_eq!(config.bindings.direction_for('a'), Some(Direction::Left));
        assert_eq!(config.bindings.direction_for('h'), Some(Direction::Left));
        assert_eq!(config.bindings.direction_for('s'), Some(Direction::Down));
        assert_eq!(config.bindings.direction_for('j'), Some(Direction::Down));
        assert_eq!(config.bindings.direction_for('d'), Some(Direction::Right));
        assert_eq!(config.bindings.direction_for('l'), Some(Direction::Right));
    }

    #[test]
    fn built_in_profiles_are_independent() {
        let wasd = InputConfig::resolve(&args(&["--keys", "wasd"]), None, None).unwrap();
        assert_eq!(wasd.bindings.direction_for('d'), Some(Direction::Right));
        assert_eq!(wasd.bindings.direction_for('l'), None);

        let hjkl = InputConfig::resolve(&args(&["--keys=hjkl"]), None, None).unwrap();
        assert_eq!(hjkl.bindings.direction_for('l'), Some(Direction::Right));
        assert_eq!(hjkl.bindings.direction_for('d'), None);
    }

    #[test]
    fn custom_override_replaces_one_direction_without_touching_game_semantics() {
        let config =
            InputConfig::resolve(&args(&["--keys", "both", "--bind", "right=rx"]), None, None)
                .unwrap();
        assert_eq!(config.bindings.direction_for('r'), Some(Direction::Right));
        assert_eq!(config.bindings.direction_for('X'), Some(Direction::Right));
        assert_eq!(config.bindings.direction_for('d'), None);
        assert_eq!(config.bindings.direction_for('l'), None);
        assert_eq!(config.bindings.command_for('r'), Some(Command::Move(1, 0)));
    }

    #[test]
    fn invalid_and_ambiguous_custom_bindings_fail_closed() {
        for invalid in [
            vec!["--bind", "up=q"],
            vec!["--bind", "up=:"],
            vec!["--bind", "up=?"],
            vec!["--bind", "up=ii"],
            vec!["--bind", "up="],
        ] {
            assert!(InputConfig::resolve(&args(&invalid), None, None).is_err());
        }
        assert!(
            InputConfig::resolve(&args(&["--bind", "up=i", "--bind", "left=i"]), None, None)
                .is_err()
        );
        assert!(
            InputConfig::resolve(&args(&["--bind", "up=i", "--bind", "up=k"]), None, None).is_err()
        );
        assert!(InputConfig::resolve(&[], None, Some("up=i,up=k")).is_err());
    }

    #[test]
    fn cli_profile_resets_environment_overrides_then_cli_bindings_apply() {
        let reset = InputConfig::resolve(&args(&["--keys", "wasd"]), Some("hjkl"), Some("right=r"))
            .unwrap();
        assert_eq!(reset.bindings.direction_for('d'), Some(Direction::Right));
        assert_eq!(reset.bindings.direction_for('l'), None);
        assert_eq!(reset.bindings.direction_for('r'), None);

        let overridden = InputConfig::resolve(
            &args(&["--keys", "wasd", "--bind", "right=r"]),
            Some("hjkl"),
            Some("right=x"),
        )
        .unwrap();
        assert_eq!(
            overridden.bindings.direction_for('r'),
            Some(Direction::Right)
        );
        assert_eq!(overridden.bindings.direction_for('d'), None);
        assert_eq!(overridden.bindings.direction_for('x'), None);
    }

    #[test]
    fn repeated_cli_profile_is_rejected_as_ambiguous() {
        assert!(
            InputConfig::resolve(&args(&["--keys", "wasd", "--keys", "hjkl"]), None, None).is_err()
        );
    }

    #[test]
    fn environment_binding_lists_reject_empty_segments_instead_of_skipping_them() {
        for invalid in ["", ",up=i", "up=i,", "up=i,,left=a", "up=i,   ,left=a"] {
            let error = InputConfig::resolve(&[], None, Some(invalid)).unwrap_err();
            assert!(
                error.contains("empty entry"),
                "unexpected error for {invalid:?}: {error}"
            );
        }
    }
}
