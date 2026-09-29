use std::fmt;

use sha2::{Digest, Sha256};

use crate::world::{EditEvent, EditOperation, EventId};

pub const MAX_PROVENANCE_RECORDS: usize = 8_192;
const ZERO_HASH: [u8; 32] = [0; 32];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvenanceRecord {
    audit_sequence: u64,
    recorded_at_unix_ms: u64,
    event_id: EventId,
    actor: String,
    base_revision: u64,
    revision: u64,
    governance_revision: u64,
    change_description: String,
    previous_hash: [u8; 32],
    hash: [u8; 32],
}

impl ProvenanceRecord {
    pub const fn audit_sequence(&self) -> u64 {
        self.audit_sequence
    }

    pub const fn recorded_at_unix_ms(&self) -> u64 {
        self.recorded_at_unix_ms
    }

    pub const fn event_id(&self) -> EventId {
        self.event_id
    }

    pub fn actor(&self) -> &str {
        &self.actor
    }

    pub const fn base_revision(&self) -> u64 {
        self.base_revision
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub const fn governance_revision(&self) -> u64 {
        self.governance_revision
    }

    pub fn change_description(&self) -> &str {
        &self.change_description
    }

    pub const fn previous_hash(&self) -> [u8; 32] {
        self.previous_hash
    }

    pub const fn hash(&self) -> [u8; 32] {
        self.hash
    }

    pub fn previous_hash_hex(&self) -> String {
        hex(&self.previous_hash)
    }

    pub fn hash_hex(&self) -> String {
        hex(&self.hash)
    }

    pub fn encode_tsv(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.audit_sequence,
            self.recorded_at_unix_ms,
            self.event_id.node,
            self.event_id.sequence,
            self.actor,
            self.base_revision,
            self.revision,
            self.governance_revision,
            self.change_description,
            self.previous_hash_hex(),
            self.hash_hex(),
        )
    }

    pub fn decode_tsv(line: &str) -> Result<Self, ProvenanceError> {
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() != 11 {
            return Err(ProvenanceError::Malformed(
                "audit record field count is invalid",
            ));
        }
        let parse_u64 = |value: &str| {
            value
                .parse::<u64>()
                .map_err(|_| ProvenanceError::Malformed("audit record integer is invalid"))
        };
        let event_node = fields[2]
            .parse::<u32>()
            .map_err(|_| ProvenanceError::Malformed("audit event node is invalid"))?;
        let actor = fields[4];
        let description = fields[8];
        validate_text(actor, "actor")?;
        validate_text(description, "change description")?;
        Ok(Self {
            audit_sequence: parse_u64(fields[0])?,
            recorded_at_unix_ms: parse_u64(fields[1])?,
            event_id: EventId {
                node: event_node,
                sequence: parse_u64(fields[3])?,
            },
            actor: actor.to_string(),
            base_revision: parse_u64(fields[5])?,
            revision: parse_u64(fields[6])?,
            governance_revision: parse_u64(fields[7])?,
            change_description: description.to_string(),
            previous_hash: parse_hash(fields[9])?,
            hash: parse_hash(fields[10])?,
        })
    }

    fn recompute_hash(&self) -> [u8; 32] {
        record_hash(HashMaterial {
            previous_hash: self.previous_hash,
            audit_sequence: self.audit_sequence,
            recorded_at_unix_ms: self.recorded_at_unix_ms,
            event_id: self.event_id,
            actor: &self.actor,
            base_revision: self.base_revision,
            revision: self.revision,
            governance_revision: self.governance_revision,
            change_description: &self.change_description,
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProvenanceLog {
    records: Vec<ProvenanceRecord>,
}

impl ProvenanceLog {
    pub const fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }

    pub fn from_records(records: Vec<ProvenanceRecord>) -> Result<Self, ProvenanceError> {
        if records.len() > MAX_PROVENANCE_RECORDS {
            return Err(ProvenanceError::TooManyRecords {
                count: records.len(),
                limit: MAX_PROVENANCE_RECORDS,
            });
        }
        let log = Self { records };
        log.verify()?;
        Ok(log)
    }

    pub fn records(&self) -> &[ProvenanceRecord] {
        &self.records
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn chain_tip_hex(&self) -> String {
        self.records
            .last()
            .map(ProvenanceRecord::hash_hex)
            .unwrap_or_else(|| hex(&ZERO_HASH))
    }

    pub fn append_event(
        &mut self,
        event: &EditEvent,
        recorded_at_unix_ms: u64,
    ) -> Result<&ProvenanceRecord, ProvenanceError> {
        if self.records.len() >= MAX_PROVENANCE_RECORDS {
            return Err(ProvenanceError::TooManyRecords {
                count: self.records.len().saturating_add(1),
                limit: MAX_PROVENANCE_RECORDS,
            });
        }
        validate_text(&event.actor, "actor")?;
        let governance_revision = event
            .governance_revision
            .ok_or(ProvenanceError::MissingGovernanceRevision)?;
        let description = describe_edit(event);
        validate_text(&description, "change description")?;
        let audit_sequence = u64::try_from(self.records.len())
            .unwrap_or(u64::MAX)
            .saturating_add(1);
        let previous_hash = self.records.last().map_or(ZERO_HASH, |record| record.hash);
        let hash = record_hash(HashMaterial {
            previous_hash,
            audit_sequence,
            recorded_at_unix_ms,
            event_id: event.event_id,
            actor: &event.actor,
            base_revision: event.base_revision,
            revision: event.revision,
            governance_revision,
            change_description: &description,
        });
        self.records.push(ProvenanceRecord {
            audit_sequence,
            recorded_at_unix_ms,
            event_id: event.event_id,
            actor: event.actor.clone(),
            base_revision: event.base_revision,
            revision: event.revision,
            governance_revision,
            change_description: description,
            previous_hash,
            hash,
        });
        Ok(self.records.last().expect("record was just appended"))
    }

    pub fn verify(&self) -> Result<(), ProvenanceError> {
        let mut previous_hash = ZERO_HASH;
        let mut previous_revision = None;
        for (index, record) in self.records.iter().enumerate() {
            let expected_sequence = u64::try_from(index).unwrap_or(u64::MAX).saturating_add(1);
            if record.audit_sequence != expected_sequence {
                return Err(ProvenanceError::SequenceMismatch {
                    expected: expected_sequence,
                    actual: record.audit_sequence,
                });
            }
            if record.previous_hash != previous_hash {
                return Err(ProvenanceError::ChainMismatch {
                    sequence: record.audit_sequence,
                });
            }
            if record.hash != record.recompute_hash() {
                return Err(ProvenanceError::HashMismatch {
                    sequence: record.audit_sequence,
                });
            }
            if record.event_id.sequence == 0
                || record.revision != record.base_revision.saturating_add(1)
            {
                return Err(ProvenanceError::Malformed(
                    "audit event identity or world revision transition is invalid",
                ));
            }
            if let Some(revision) = previous_revision {
                if record.base_revision != revision {
                    return Err(ProvenanceError::WorldRevisionMismatch {
                        expected: revision,
                        actual: record.base_revision,
                    });
                }
            }
            previous_revision = Some(record.revision);
            previous_hash = record.hash;
        }
        Ok(())
    }

    pub fn validate_event(&self, index: usize, event: &EditEvent) -> Result<(), ProvenanceError> {
        let record = self
            .records
            .get(index)
            .ok_or(ProvenanceError::MissingRecord { index })?;
        let governance_revision = event
            .governance_revision
            .ok_or(ProvenanceError::MissingGovernanceRevision)?;
        if record.event_id != event.event_id
            || record.actor != event.actor
            || record.base_revision != event.base_revision
            || record.revision != event.revision
            || record.governance_revision != governance_revision
            || record.change_description != describe_edit(event)
        {
            return Err(ProvenanceError::EventMismatch {
                sequence: record.audit_sequence,
            });
        }
        Ok(())
    }

    pub fn to_jsonl(&self) -> Result<String, ProvenanceError> {
        self.verify()?;
        let mut out = String::new();
        for record in &self.records {
            out.push_str(&format!(
                "{{\"audit_sequence\":{},\"recorded_at_unix_ms\":{},\"event_node\":{},\"event_sequence\":{},\"actor\":\"{}\",\"base_revision\":{},\"revision\":{},\"governance_revision\":{},\"change_description\":\"{}\",\"previous_hash\":\"{}\",\"hash\":\"{}\"}}\n",
                record.audit_sequence,
                record.recorded_at_unix_ms,
                record.event_id.node,
                record.event_id.sequence,
                json_escape(&record.actor),
                record.base_revision,
                record.revision,
                record.governance_revision,
                json_escape(&record.change_description),
                record.previous_hash_hex(),
                record.hash_hex(),
            ));
        }
        Ok(out)
    }
}

pub fn describe_edit(event: &EditEvent) -> String {
    let operation = match &event.operation {
        EditOperation::Set { coord, material } => {
            format!("set {},{} -> {}", coord.x, coord.y, material.def().key)
        }
        EditOperation::Line {
            start,
            end,
            material,
        } => format!(
            "line {},{} -> {},{} with {}",
            start.x,
            start.y,
            end.x,
            end.y,
            material.def().key
        ),
        EditOperation::Rectangle {
            a,
            b,
            material,
            filled,
        } => format!(
            "rectangle {},{} -> {},{} with {} filled={}",
            a.x,
            a.y,
            b.x,
            b.y,
            material.def().key,
            filled
        ),
        EditOperation::FloodFill { start, material } => format!(
            "flood-fill {},{} with {}",
            start.x,
            start.y,
            material.def().key
        ),
        EditOperation::Stamp { origin, stamp } => {
            format!("stamp {} at {},{}", stamp.key(), origin.x, origin.y)
        }
    };
    format!("{operation}; {} cell(s) changed", event.changes.len())
}

fn validate_text(value: &str, field: &'static str) -> Result<(), ProvenanceError> {
    if value.is_empty() || value.contains(['\t', '\n', '\r', '\0']) {
        return Err(ProvenanceError::InvalidText(field));
    }
    Ok(())
}

struct HashMaterial<'a> {
    previous_hash: [u8; 32],
    audit_sequence: u64,
    recorded_at_unix_ms: u64,
    event_id: EventId,
    actor: &'a str,
    base_revision: u64,
    revision: u64,
    governance_revision: u64,
    change_description: &'a str,
}

fn record_hash(material: HashMaterial<'_>) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(material.previous_hash);
    digest.update(material.audit_sequence.to_le_bytes());
    digest.update(material.recorded_at_unix_ms.to_le_bytes());
    digest.update(material.event_id.node.to_le_bytes());
    digest.update(material.event_id.sequence.to_le_bytes());
    digest.update(
        u64::try_from(material.actor.len())
            .unwrap_or(u64::MAX)
            .to_le_bytes(),
    );
    digest.update(material.actor.as_bytes());
    digest.update(material.base_revision.to_le_bytes());
    digest.update(material.revision.to_le_bytes());
    digest.update(material.governance_revision.to_le_bytes());
    digest.update(
        u64::try_from(material.change_description.len())
            .unwrap_or(u64::MAX)
            .to_le_bytes(),
    );
    digest.update(material.change_description.as_bytes());
    digest.finalize().into()
}

fn parse_hash(value: &str) -> Result<[u8; 32], ProvenanceError> {
    if value.len() != 64 {
        return Err(ProvenanceError::Malformed(
            "audit hash must be 64 hex characters",
        ));
    }
    let mut bytes = [0_u8; 32];
    let (pairs, remainder) = value.as_bytes().as_chunks::<2>();
    debug_assert!(remainder.is_empty());
    for (index, pair) in pairs.iter().enumerate() {
        let text = std::str::from_utf8(pair)
            .map_err(|_| ProvenanceError::Malformed("audit hash contains invalid UTF-8"))?;
        bytes[index] = u8::from_str_radix(text, 16)
            .map_err(|_| ProvenanceError::Malformed("audit hash contains non-hex characters"))?;
    }
    Ok(bytes)
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(HEX[usize::from(byte >> 4)]));
        out.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    out
}

fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch.is_control() => out.push_str(&format!("\\u{:04x}", u32::from(ch))),
            ch => out.push(ch),
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProvenanceError {
    TooManyRecords { count: usize, limit: usize },
    MissingGovernanceRevision,
    InvalidText(&'static str),
    SequenceMismatch { expected: u64, actual: u64 },
    ChainMismatch { sequence: u64 },
    HashMismatch { sequence: u64 },
    WorldRevisionMismatch { expected: u64, actual: u64 },
    MissingRecord { index: usize },
    EventMismatch { sequence: u64 },
    Malformed(&'static str),
}

impl fmt::Display for ProvenanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyRecords { count, limit } => {
                write!(f, "audit log has {count} records; limit is {limit}")
            }
            Self::MissingGovernanceRevision => {
                write!(
                    f,
                    "world edit is missing governance authorization provenance"
                )
            }
            Self::InvalidText(field) => write!(f, "audit {field} contains forbidden characters"),
            Self::SequenceMismatch { expected, actual } => write!(
                f,
                "audit sequence is not append-only: expected {expected}, found {actual}"
            ),
            Self::ChainMismatch { sequence } => {
                write!(
                    f,
                    "audit record {sequence} does not chain to its predecessor"
                )
            }
            Self::HashMismatch { sequence } => {
                write!(f, "audit record {sequence} hash verification failed")
            }
            Self::WorldRevisionMismatch { expected, actual } => write!(
                f,
                "audit world revision chain expected base {expected}, found {actual}"
            ),
            Self::MissingRecord { index } => {
                write!(
                    f,
                    "audit is missing replay record at zero-based index {index}"
                )
            }
            Self::EventMismatch { sequence } => write!(
                f,
                "audit record {sequence} does not match the replayed world edit"
            ),
            Self::Malformed(message) => write!(f, "malformed audit record: {message}"),
        }
    }
}

impl std::error::Error for ProvenanceError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{CellDelta, MaterialId};

    fn event(sequence: u64, base_revision: u64) -> EditEvent {
        EditEvent {
            event_id: EventId { node: 1, sequence },
            actor: "archivist".into(),
            base_revision,
            revision: base_revision + 1,
            governance_revision: Some(2),
            operation: EditOperation::Set {
                coord: crate::world::Coord::new(2 + base_revision as i32, 3),
                material: MaterialId::InkWall,
            },
            changes: vec![CellDelta {
                coord: crate::world::Coord::new(2 + base_revision as i32, 3),
                before: MaterialId::Concrete,
                after: MaterialId::InkWall,
            }],
        }
    }

    #[test]
    fn append_only_chain_round_trips_and_detects_tampering() {
        let mut log = ProvenanceLog::new();
        log.append_event(&event(1, 0), 1_700_000_000_000).unwrap();
        log.append_event(&event(2, 1), 1_700_000_000_100).unwrap();
        log.verify().unwrap();

        let encoded = log
            .records()
            .iter()
            .map(ProvenanceRecord::encode_tsv)
            .collect::<Vec<_>>();
        let records = encoded
            .iter()
            .map(|line| ProvenanceRecord::decode_tsv(line).unwrap())
            .collect::<Vec<_>>();
        let decoded = ProvenanceLog::from_records(records).unwrap();
        assert_eq!(decoded, log);
        assert!(decoded
            .to_jsonl()
            .unwrap()
            .contains("\"actor\":\"archivist\""));

        let mut tampered = decoded.records().to_vec();
        tampered[1].change_description.push_str(" forged");
        assert!(matches!(
            ProvenanceLog::from_records(tampered),
            Err(ProvenanceError::HashMismatch { sequence: 2 })
        ));
    }

    #[test]
    fn replay_validation_requires_exact_edit_identity_and_description() {
        let mut log = ProvenanceLog::new();
        let original = event(1, 0);
        log.append_event(&original, 42).unwrap();
        log.validate_event(0, &original).unwrap();

        let mut forged = original.clone();
        forged.actor = "other".into();
        assert!(matches!(
            log.validate_event(0, &forged),
            Err(ProvenanceError::EventMismatch { sequence: 1 })
        ));
    }
}
