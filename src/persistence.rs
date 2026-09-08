use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const SAVE_MAGIC: &str = "DGP1";
const SAVE_VERSION: u8 = 1;
pub const DEFAULT_SAVE_PATH: &str = ".dialectic-grid.save";
pub const MAX_JOURNAL_COMMANDS: usize = 8_192;
pub const MAX_JOURNAL_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_JOURNAL_LINE_BYTES: usize = 256;
pub const MAX_SESSION_ID_BYTES: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionJournal {
    identity: String,
    observer: bool,
    entries: Vec<String>,
    payload_bytes: usize,
}

fn validate_identity(value: &str) -> Result<(), PersistenceError> {
    if value.is_empty() || value.len() > MAX_SESSION_ID_BYTES {
        return Err(PersistenceError::Malformed(
            "session identity must contain 1..=32 ASCII characters",
        ));
    }

    if !value
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(PersistenceError::Malformed(
            "session identity contains unsupported characters",
        ));
    }
    Ok(())
}

impl Default for SessionJournal {
    fn default() -> Self {
        Self::new("local-player", false).expect("built-in identity is valid")
    }
}

impl SessionJournal {
    pub fn new(identity: &str, observer: bool) -> Result<Self, PersistenceError> {
        validate_identity(identity)?;
        Ok(Self {
            identity: identity.to_string(),
            observer,
            entries: Vec::new(),
            payload_bytes: 0,
        })
    }

    pub fn identity(&self) -> &str {
        &self.identity
    }

    pub const fn observer(&self) -> bool {
        self.observer
    }

    pub fn record(&mut self, line: &str) -> Result<(), PersistenceError> {
        validate_entry(line)?;
        if self.entries.len() >= MAX_JOURNAL_COMMANDS {
            return Err(PersistenceError::TooManyCommands {
                count: self.entries.len().saturating_add(1),
                limit: MAX_JOURNAL_COMMANDS,
            });
        }
        let next_bytes = self
            .payload_bytes
            .checked_add(line.len().saturating_add(1))
            .ok_or(PersistenceError::TooLarge {
                size: usize::MAX,
                limit: MAX_JOURNAL_BYTES,
            })?;
        if next_bytes > MAX_JOURNAL_BYTES {
            return Err(PersistenceError::TooLarge {
                size: next_bytes,
                limit: MAX_JOURNAL_BYTES,
            });
        }
        self.entries.push(line.to_string());
        self.payload_bytes = next_bytes;
        Ok(())
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn save(&self, path: &Path) -> Result<(), PersistenceError> {
        let payload = self.payload();
        let checksum = session_checksum(&self.identity, self.observer, &payload);
        let header = format!(
            "{SAVE_MAGIC}\t{SAVE_VERSION}\t{}\t{checksum:016x}\t{}\t{}\n",
            self.entries.len(),
            self.identity,
            if self.observer { "observer" } else { "player" }
        );
        let total = header.len().saturating_add(payload.len());
        let limit = MAX_JOURNAL_BYTES.saturating_add(128);
        if total > limit {
            return Err(PersistenceError::TooLarge { size: total, limit });
        }

        let temp = temporary_sibling(path)?;
        let result = (|| {
            let mut file = OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .open(&temp)
                .map_err(PersistenceError::Io)?;
            file.write_all(header.as_bytes())
                .and_then(|()| file.write_all(payload.as_bytes()))
                .and_then(|()| file.sync_all())
                .map_err(PersistenceError::Io)?;
            fs::rename(&temp, path).map_err(PersistenceError::Io)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }

    pub fn load(path: &Path) -> Result<Self, PersistenceError> {
        let bytes = fs::read(path).map_err(PersistenceError::Io)?;
        let limit = MAX_JOURNAL_BYTES.saturating_add(128);
        if bytes.len() > limit {
            return Err(PersistenceError::TooLarge {
                size: bytes.len(),
                limit,
            });
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| PersistenceError::InvalidUtf8)?;
        let (header, payload) = text.split_once('\n').ok_or(PersistenceError::Malformed(
            "missing save header terminator",
        ))?;
        let fields = header.split('\t').collect::<Vec<_>>();
        if fields.len() != 6 || fields[0] != SAVE_MAGIC {
            return Err(PersistenceError::Malformed("invalid save header"));
        }
        let version = fields[1]
            .parse::<u8>()
            .map_err(|_| PersistenceError::Malformed("invalid save version"))?;
        if version != SAVE_VERSION {
            return Err(PersistenceError::UnsupportedVersion(version));
        }
        let expected_count = fields[2]
            .parse::<usize>()
            .map_err(|_| PersistenceError::Malformed("invalid save command count"))?;
        if expected_count > MAX_JOURNAL_COMMANDS {
            return Err(PersistenceError::TooManyCommands {
                count: expected_count,
                limit: MAX_JOURNAL_COMMANDS,
            });
        }
        let expected_checksum = u64::from_str_radix(fields[3], 16)
            .map_err(|_| PersistenceError::Malformed("invalid save checksum"))?;
        validate_identity(fields[4])?;
        let observer = match fields[5] {
            "player" => false,
            "observer" => true,
            _ => return Err(PersistenceError::Malformed("invalid save session role")),
        };
        if session_checksum(fields[4], observer, payload) != expected_checksum {
            return Err(PersistenceError::ChecksumMismatch);
        }

        let mut journal = Self::new(fields[4], observer)?;
        for entry in payload.split_terminator('\n') {
            journal.record(entry)?;
        }
        if journal.len() != expected_count {
            return Err(PersistenceError::CommandCountMismatch {
                expected: expected_count,
                actual: journal.len(),
            });
        }
        Ok(journal)
    }

    fn payload(&self) -> String {
        let mut payload = String::with_capacity(self.payload_bytes);
        for entry in &self.entries {
            payload.push_str(entry);
            payload.push('\n');
        }
        payload
    }
}

fn validate_entry(line: &str) -> Result<(), PersistenceError> {
    if line.is_empty() {
        return Err(PersistenceError::Malformed("empty replay command"));
    }
    if line.len() > MAX_JOURNAL_LINE_BYTES {
        return Err(PersistenceError::LineTooLong {
            size: line.len(),
            limit: MAX_JOURNAL_LINE_BYTES,
        });
    }
    if line.contains(['\n', '\r', '\0']) {
        return Err(PersistenceError::Malformed(
            "replay command contains a forbidden control byte",
        ));
    }
    Ok(())
}

fn temporary_sibling(path: &Path) -> Result<PathBuf, PersistenceError> {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .ok_or(PersistenceError::Malformed("save path has no file name"))?;
    Ok(path.with_file_name(format!(".{file_name}.tmp.{}", std::process::id())))
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn session_checksum(identity: &str, observer: bool, payload: &str) -> u64 {
    let role = if observer { "observer" } else { "player" };
    let mut canonical = Vec::with_capacity(identity.len() + role.len() + payload.len() + 2);
    canonical.extend_from_slice(identity.as_bytes());
    canonical.push(0);
    canonical.extend_from_slice(role.as_bytes());
    canonical.push(0);
    canonical.extend_from_slice(payload.as_bytes());
    fnv1a64(&canonical)
}

#[derive(Debug)]
pub enum PersistenceError {
    Io(std::io::Error),
    InvalidUtf8,
    UnsupportedVersion(u8),
    ChecksumMismatch,
    TooManyCommands { count: usize, limit: usize },
    TooLarge { size: usize, limit: usize },
    LineTooLong { size: usize, limit: usize },
    CommandCountMismatch { expected: usize, actual: usize },
    Malformed(&'static str),
}

impl fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "I/O error: {error}"),
            Self::InvalidUtf8 => write!(f, "save file is not valid UTF-8"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported session save version {version}")
            }
            Self::ChecksumMismatch => write!(f, "session save checksum mismatch"),
            Self::TooManyCommands { count, limit } => {
                write!(f, "session journal has {count} commands; limit is {limit}")
            }
            Self::TooLarge { size, limit } => {
                write!(f, "session save is {size} bytes; limit is {limit}")
            }
            Self::LineTooLong { size, limit } => {
                write!(f, "session command is {size} bytes; limit is {limit}")
            }
            Self::CommandCountMismatch { expected, actual } => write!(
                f,
                "session save declared {expected} commands but decoded {actual}"
            ),
            Self::Malformed(message) => write!(f, "malformed session save: {message}"),
        }
    }
}

impl std::error::Error for PersistenceError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "dialectic-grid-{label}-{}-{}.save",
            std::process::id(),
            fnv1a64(label.as_bytes())
        ))
    }

    #[test]
    fn journal_round_trips_with_checksum_and_atomic_replace() {
        let path = temp_path("roundtrip");
        let _ = fs::remove_file(&path);
        let mut journal = SessionJournal::new("archivist_7", true).unwrap();
        journal.record("d").unwrap();
        journal.record("build on").unwrap();
        journal.record("put 6 4").unwrap();
        journal.save(&path).unwrap();

        assert_eq!(SessionJournal::load(&path).unwrap(), journal);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn corrupted_payload_fails_closed() {
        let path = temp_path("corrupt");
        let _ = fs::remove_file(&path);
        let mut journal = SessionJournal::default();
        journal.record("d").unwrap();
        journal.save(&path).unwrap();
        let mut bytes = fs::read(&path).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(&path, bytes).unwrap();

        assert!(matches!(
            SessionJournal::load(&path),
            Err(PersistenceError::ChecksumMismatch)
        ));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_metadata_rejects_unbounded_or_unsafe_session_identity() {
        assert!(SessionJournal::new("", false).is_err());
        assert!(SessionJournal::new("../../peer", false).is_err());
        assert!(SessionJournal::new(&"x".repeat(MAX_SESSION_ID_BYTES + 1), false).is_err());
    }

    #[test]
    fn session_role_tampering_breaks_the_checksum_instead_of_escalating_access() {
        let path = temp_path("role-tamper");
        let _ = fs::remove_file(&path);
        let mut journal = SessionJournal::new("spectator_7", true).unwrap();
        journal.record("east").unwrap();
        journal.save(&path).unwrap();

        let original = fs::read_to_string(&path).unwrap();
        let tampered = original.replacen("\tobserver\n", "\tplayer\n", 1);
        assert_ne!(tampered, original);
        fs::write(&path, tampered).unwrap();
        assert!(matches!(
            SessionJournal::load(&path),
            Err(PersistenceError::ChecksumMismatch)
        ));
        fs::remove_file(path).unwrap();
    }
}
