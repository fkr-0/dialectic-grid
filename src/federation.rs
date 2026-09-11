use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

use crate::exploration::{validate_session_identity, AmbientPhase, SessionRole};
use crate::governance::{
    GovernanceError, GovernanceEvent, GovernanceState, ProposalId, RuleChange, Tally,
};
use crate::interaction::{
    entity_definition, within_entity_radius, InteractionError, InteractionEvent, InteractionState,
    SemanticEntityId, SemanticEntityState, MAX_INTERACTION_ACTOR_BYTES, MAX_INTERACTION_EVENTS,
};
use crate::knowledge::{
    LearningEvent, QuestId, ReviewSchedule, ReviewScheduleError, QUEST_STAGE_COUNT,
};
use crate::mastery::{
    MasteryGraph, MasteryNodeId, MasteryReplayError, MasteryState, SYNTH_CONTEXTUAL_TRUST,
    SYNTH_VERIFIABLE_PUBLICATION,
};
use crate::world::{
    district_at, CellDelta, Coord, DeltaError, DistrictId, EditEvent, EditOperation, EventId,
    MaterialId, StampId, World,
};

pub mod delta;
pub mod snapshot;
pub mod transport;

pub const PROTOCOL_MAGIC: [u8; 4] = *b"DGF1";
pub const LEGACY_PROTOCOL_VERSION: u8 = 1;
pub const PROTOCOL_VERSION: u8 = 2;
pub const MAX_ENVELOPE_BYTES: usize = 4096;
pub const MAX_ACTOR_BYTES: usize = 64;
pub const MAX_SUBJECT_BYTES: usize = 64;
pub const MAX_CELL_DELTAS: usize = 256;
pub const MAX_PENDING_EVENTS: usize = 64;
pub const MAX_HISTORY_EVENTS: usize = 256;
pub const MAX_LINEAGE_CHECKPOINTS: usize = 1024;
pub const MAX_LEARNERS: usize = 64;
pub const LINEAGE_SEED: u64 = 0xcbf29ce484222325;
pub const PRESENCE_MAGIC: [u8; 4] = *b"DGPX";
pub const PRESENCE_VERSION: u8 = 1;
pub const MAX_PRESENCE_BYTES: usize = 96;

const HEADER_BYTES: usize = 36;
const LEARNING_EVENT_LOG_LIMIT: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PeerId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeIdentity {
    pub peer: PeerId,
    pub node: u32,
}

/// Bounded advisory presence for lobbies/spectators.
///
/// Presence is intentionally outside `SemanticEvent`: decoding it cannot mutate
/// `ReplicaState`, advance semantic cursors, or grant capabilities. Transport
/// authentication/authorization remains the authority for federation access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresenceSummary {
    pub node: NodeIdentity,
    pub identity: String,
    pub role: SessionRole,
    pub coord: Coord,
    pub district: DistrictId,
    pub phase: AmbientPhase,
}

impl PresenceSummary {
    pub fn new(
        node: NodeIdentity,
        identity: impl Into<String>,
        role: SessionRole,
        coord: Coord,
        phase: AmbientPhase,
    ) -> Result<Self, PresenceError> {
        let identity = identity.into();
        validate_session_identity(&identity).map_err(|_| PresenceError::InvalidIdentity)?;
        let district = district_at(coord).ok_or(PresenceError::Malformed(
            "presence coordinate is outside the district schema",
        ))?;
        Ok(Self {
            node,
            identity,
            role,
            coord,
            district,
            phase,
        })
    }

    pub fn encode(&self) -> Result<Vec<u8>, PresenceError> {
        validate_session_identity(&self.identity).map_err(|_| PresenceError::InvalidIdentity)?;
        if district_at(self.coord) != Some(self.district) {
            return Err(PresenceError::Malformed(
                "presence district does not match global coordinate",
            ));
        }
        let identity_len = u8::try_from(self.identity.len())
            .map_err(|_| PresenceError::Malformed("presence identity length overflow"))?;
        let mut out = Vec::with_capacity(33 + self.identity.len());
        out.extend_from_slice(&PRESENCE_MAGIC);
        out.push(PRESENCE_VERSION);
        out.push(match self.role {
            SessionRole::Player => 0,
            SessionRole::Observer => 1,
        });
        out.push(self.district as u8);
        out.push(self.phase.tag());
        out.extend_from_slice(&self.node.peer.0.to_le_bytes());
        out.extend_from_slice(&self.node.node.to_le_bytes());
        out.extend_from_slice(&self.coord.x.to_le_bytes());
        out.extend_from_slice(&self.coord.y.to_le_bytes());
        out.push(identity_len);
        out.extend_from_slice(self.identity.as_bytes());
        let checksum = fnv1a32_parts(&out, &[]);
        out.extend_from_slice(&checksum.to_le_bytes());
        if out.len() > MAX_PRESENCE_BYTES {
            return Err(PresenceError::TooLarge {
                size: out.len(),
                limit: MAX_PRESENCE_BYTES,
            });
        }
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, PresenceError> {
        const FIXED_PREFIX: usize = 29;
        const CHECKSUM_BYTES: usize = 4;
        if bytes.len() > MAX_PRESENCE_BYTES {
            return Err(PresenceError::TooLarge {
                size: bytes.len(),
                limit: MAX_PRESENCE_BYTES,
            });
        }
        if bytes.len() < FIXED_PREFIX + CHECKSUM_BYTES {
            return Err(PresenceError::Truncated);
        }
        if bytes[..4] != PRESENCE_MAGIC {
            return Err(PresenceError::BadMagic);
        }
        if bytes[4] != PRESENCE_VERSION {
            return Err(PresenceError::UnsupportedVersion(bytes[4]));
        }
        let role = match bytes[5] {
            0 => SessionRole::Player,
            1 => SessionRole::Observer,
            _ => return Err(PresenceError::Malformed("invalid presence role tag")),
        };
        let district = DistrictId::from_tag(bytes[6])
            .ok_or(PresenceError::Malformed("invalid presence district tag"))?;
        let phase = AmbientPhase::from_tag(bytes[7])
            .ok_or(PresenceError::Malformed("invalid presence phase tag"))?;
        let node = NodeIdentity::new(
            u64::from_le_bytes(bytes[8..16].try_into().expect("presence peer slice")),
            u32::from_le_bytes(bytes[16..20].try_into().expect("presence node slice")),
        );
        let coord = Coord::new(
            i32::from_le_bytes(bytes[20..24].try_into().expect("presence x slice")),
            i32::from_le_bytes(bytes[24..28].try_into().expect("presence y slice")),
        );
        let identity_len = usize::from(bytes[28]);
        let expected = FIXED_PREFIX
            .checked_add(identity_len)
            .and_then(|length| length.checked_add(CHECKSUM_BYTES))
            .ok_or(PresenceError::Malformed("presence length overflow"))?;
        if expected != bytes.len() {
            return Err(if expected > bytes.len() {
                PresenceError::Truncated
            } else {
                PresenceError::TrailingBytes
            });
        }
        let checksum_at = FIXED_PREFIX + identity_len;
        let checksum = u32::from_le_bytes(
            bytes[checksum_at..checksum_at + 4]
                .try_into()
                .expect("presence checksum slice"),
        );
        if fnv1a32_parts(&bytes[..checksum_at], &[]) != checksum {
            return Err(PresenceError::ChecksumMismatch);
        }
        let identity = std::str::from_utf8(&bytes[FIXED_PREFIX..checksum_at])
            .map_err(|_| PresenceError::InvalidIdentity)?
            .to_owned();
        validate_session_identity(&identity).map_err(|_| PresenceError::InvalidIdentity)?;
        if district_at(coord) != Some(district) {
            return Err(PresenceError::Malformed(
                "presence district does not match global coordinate",
            ));
        }
        Ok(Self {
            node,
            identity,
            role,
            coord,
            district,
            phase,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PresenceError {
    TooLarge { size: usize, limit: usize },
    Truncated,
    TrailingBytes,
    BadMagic,
    UnsupportedVersion(u8),
    InvalidIdentity,
    ChecksumMismatch,
    Malformed(&'static str),
}

impl fmt::Display for PresenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { size, limit } => {
                write!(f, "presence size {size} exceeds limit {limit}")
            }
            Self::Truncated => f.write_str("presence packet is truncated"),
            Self::TrailingBytes => f.write_str("presence packet has trailing bytes"),
            Self::BadMagic => f.write_str("presence magic does not match DGPX"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported presence version {version}")
            }
            Self::InvalidIdentity => f.write_str("presence session identity is invalid"),
            Self::ChecksumMismatch => f.write_str("presence checksum mismatch"),
            Self::Malformed(reason) => write!(f, "malformed presence: {reason}"),
        }
    }
}

impl std::error::Error for PresenceError {}

pub(crate) fn lineage_step(previous: u64, bytes: &[u8]) -> u64 {
    let mut hash = previous;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

impl NodeIdentity {
    pub const fn new(peer: u64, node: u32) -> Self {
        Self {
            peer: PeerId(peer),
            node,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TransportEventId {
    pub origin: NodeIdentity,
    pub sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReconnectCursor {
    pub origin: NodeIdentity,
    pub next_sequence: u64,
}

impl ReconnectCursor {
    pub const fn fresh(origin: NodeIdentity) -> Self {
        Self {
            origin,
            next_sequence: 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SemanticEvent {
    World(EditEvent),
    Learning {
        subject: String,
        event: LearningEvent,
    },
    Governance(GovernanceEvent),
    Interaction {
        subject: String,
        event: InteractionEvent,
    },
}

impl SemanticEvent {
    const fn kind(&self) -> u8 {
        match self {
            Self::World(_) => 1,
            Self::Learning { .. } => 2,
            Self::Governance(_) => 3,
            Self::Interaction { .. } => 4,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventEnvelope {
    pub version: u8,
    pub event_id: TransportEventId,
    pub event: SemanticEvent,
}

impl EventEnvelope {
    pub fn new(event_id: TransportEventId, event: SemanticEvent) -> Result<Self, ProtocolError> {
        let envelope = Self {
            version: PROTOCOL_VERSION,
            event_id,
            event,
        };
        envelope.validate()?;
        Ok(envelope)
    }

    pub fn encode(&self) -> Result<Vec<u8>, ProtocolError> {
        self.validate()?;
        let payload = encode_semantic_event(self.version, &self.event)?;
        let total = HEADER_BYTES
            .checked_add(payload.len())
            .ok_or(ProtocolError::IntegerOverflow("envelope size"))?;
        if total > MAX_ENVELOPE_BYTES {
            return Err(ProtocolError::EnvelopeTooLarge {
                size: total,
                limit: MAX_ENVELOPE_BYTES,
            });
        }

        let payload_len = u32::try_from(payload.len())
            .map_err(|_| ProtocolError::IntegerOverflow("payload length"))?;
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(&PROTOCOL_MAGIC);
        out.push(self.version);
        out.push(self.event.kind());
        out.extend_from_slice(&0_u16.to_le_bytes());
        out.extend_from_slice(&self.event_id.origin.peer.0.to_le_bytes());
        out.extend_from_slice(&self.event_id.origin.node.to_le_bytes());
        out.extend_from_slice(&self.event_id.sequence.to_le_bytes());
        out.extend_from_slice(&payload_len.to_le_bytes());
        let checksum = fnv1a32_parts(&out, &payload);
        out.extend_from_slice(&checksum.to_le_bytes());
        out.extend_from_slice(&payload);
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ProtocolError> {
        if bytes.len() > MAX_ENVELOPE_BYTES {
            return Err(ProtocolError::EnvelopeTooLarge {
                size: bytes.len(),
                limit: MAX_ENVELOPE_BYTES,
            });
        }
        if bytes.len() < HEADER_BYTES {
            return Err(ProtocolError::Truncated);
        }
        if bytes[..4] != PROTOCOL_MAGIC {
            return Err(ProtocolError::BadMagic);
        }
        let version = bytes[4];
        if !matches!(version, LEGACY_PROTOCOL_VERSION | PROTOCOL_VERSION) {
            return Err(ProtocolError::UnsupportedVersion(version));
        }
        let kind = bytes[5];
        if bytes[6] != 0 || bytes[7] != 0 {
            return Err(ProtocolError::Malformed("reserved header bits are nonzero"));
        }

        let peer = u64::from_le_bytes(bytes[8..16].try_into().expect("fixed header slice"));
        let node = u32::from_le_bytes(bytes[16..20].try_into().expect("fixed header slice"));
        let sequence = u64::from_le_bytes(bytes[20..28].try_into().expect("fixed header slice"));
        let payload_len =
            u32::from_le_bytes(bytes[28..32].try_into().expect("fixed header slice")) as usize;
        let checksum = u32::from_le_bytes(bytes[32..36].try_into().expect("fixed header slice"));
        if sequence == 0 {
            return Err(ProtocolError::Malformed(
                "transport sequence must start at one",
            ));
        }
        let expected_len = HEADER_BYTES
            .checked_add(payload_len)
            .ok_or(ProtocolError::IntegerOverflow("payload length"))?;
        if expected_len != bytes.len() {
            return Err(if expected_len > bytes.len() {
                ProtocolError::Truncated
            } else {
                ProtocolError::TrailingBytes
            });
        }
        let payload = &bytes[HEADER_BYTES..];
        if fnv1a32_parts(&bytes[..32], payload) != checksum {
            return Err(ProtocolError::ChecksumMismatch);
        }

        let event_id = TransportEventId {
            origin: NodeIdentity::new(peer, node),
            sequence,
        };
        let event = decode_semantic_event(version, kind, payload)?;
        let envelope = Self {
            version,
            event_id,
            event,
        };
        envelope.validate()?;
        Ok(envelope)
    }

    fn validate(&self) -> Result<(), ProtocolError> {
        if !matches!(self.version, LEGACY_PROTOCOL_VERSION | PROTOCOL_VERSION) {
            return Err(ProtocolError::UnsupportedVersion(self.version));
        }
        if self.event_id.sequence == 0 {
            return Err(ProtocolError::Malformed(
                "transport sequence must start at one",
            ));
        }
        validate_semantic_event(self.version, self.event_id.origin, &self.event)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    BadMagic,
    UnsupportedVersion(u8),
    Truncated,
    TrailingBytes,
    ChecksumMismatch,
    EnvelopeTooLarge {
        size: usize,
        limit: usize,
    },
    StringTooLong {
        field: &'static str,
        size: usize,
        limit: usize,
    },
    TooManyCellDeltas {
        count: usize,
        limit: usize,
    },
    IntegerOverflow(&'static str),
    Malformed(&'static str),
    InvalidTag {
        field: &'static str,
        value: u64,
    },
    IdentityMismatch {
        envelope_node: u32,
        event_node: u32,
    },
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMagic => write!(f, "invalid federation envelope magic"),
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported federation protocol version {version}")
            }
            Self::Truncated => write!(f, "truncated federation envelope"),
            Self::TrailingBytes => write!(f, "federation envelope has trailing bytes"),
            Self::ChecksumMismatch => write!(f, "federation envelope checksum mismatch"),
            Self::EnvelopeTooLarge { size, limit } => {
                write!(f, "federation envelope is {size} bytes; limit is {limit}")
            }
            Self::StringTooLong { field, size, limit } => {
                write!(f, "{field} is {size} bytes; limit is {limit}")
            }
            Self::TooManyCellDeltas { count, limit } => write!(
                f,
                "world delta has {count} cells; transport limit is {limit}"
            ),
            Self::IntegerOverflow(field) => {
                write!(f, "{field} does not fit the wire representation")
            }
            Self::Malformed(message) => write!(f, "malformed federation envelope: {message}"),
            Self::InvalidTag { field, value } => write!(f, "invalid {field} tag {value}"),
            Self::IdentityMismatch {
                envelope_node,
                event_node,
            } => write!(
                f,
                "world event node {event_node} does not match envelope node {envelope_node}"
            ),
        }
    }
}

impl std::error::Error for ProtocolError {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct JournalEntry {
    sequence: u64,
    bytes: Vec<u8>,
    lineage_after: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticJournal {
    origin: NodeIdentity,
    next_sequence: u64,
    capacity: usize,
    entries: VecDeque<JournalEntry>,
    lineage_hash: u64,
    lineage_checkpoints: VecDeque<(u64, u64)>,
}

impl SemanticJournal {
    pub fn new(origin: NodeIdentity, capacity: usize) -> Result<Self, JournalError> {
        if !(1..=MAX_HISTORY_EVENTS).contains(&capacity) {
            return Err(JournalError::InvalidCapacity(capacity));
        }
        Ok(Self {
            origin,
            next_sequence: 1,
            capacity,
            entries: VecDeque::new(),
            lineage_hash: LINEAGE_SEED,
            lineage_checkpoints: VecDeque::new(),
        })
    }

    pub const fn origin(&self) -> NodeIdentity {
        self.origin
    }

    pub const fn next_sequence(&self) -> u64 {
        self.next_sequence
    }

    pub const fn lineage_hash(&self) -> u64 {
        self.lineage_hash
    }

    pub(crate) fn lineage_at_cursor(&self, cursor: u64) -> Option<u64> {
        if cursor == 1 {
            return Some(LINEAGE_SEED);
        }
        if cursor == self.next_sequence {
            return Some(self.lineage_hash);
        }
        self.entries
            .iter()
            .find(|entry| entry.sequence.saturating_add(1) == cursor)
            .map(|entry| entry.lineage_after)
            .or_else(|| {
                self.lineage_checkpoints
                    .iter()
                    .find(|(checkpoint_cursor, _)| *checkpoint_cursor == cursor)
                    .map(|(_, hash)| *hash)
            })
    }

    pub fn publish(&mut self, event: SemanticEvent) -> Result<Vec<u8>, JournalError> {
        let sequence = self.next_sequence;
        let envelope = EventEnvelope::new(
            TransportEventId {
                origin: self.origin,
                sequence,
            },
            event,
        )?;
        let bytes = envelope.encode()?;
        self.lineage_hash = lineage_step(self.lineage_hash, &bytes);
        self.lineage_checkpoints
            .push_back((sequence.saturating_add(1), self.lineage_hash));
        while self.lineage_checkpoints.len() > MAX_LINEAGE_CHECKPOINTS {
            self.lineage_checkpoints.pop_front();
        }
        self.entries.push_back(JournalEntry {
            sequence,
            bytes: bytes.clone(),
            lineage_after: self.lineage_hash,
        });
        self.next_sequence = self.next_sequence.saturating_add(1);
        while self.entries.len() > self.capacity {
            self.entries.pop_front();
        }
        Ok(bytes)
    }

    pub fn replay_from(&self, cursor: ReconnectCursor) -> Result<Vec<Vec<u8>>, JournalError> {
        if cursor.origin != self.origin {
            return Err(JournalError::WrongOrigin {
                expected: self.origin,
                got: cursor.origin,
            });
        }
        if cursor.next_sequence > self.next_sequence {
            return Err(JournalError::CursorAhead {
                cursor: cursor.next_sequence,
                next: self.next_sequence,
            });
        }
        if let Some(oldest) = self.entries.front().map(|entry| entry.sequence) {
            if cursor.next_sequence < oldest {
                return Err(JournalError::HistoryGap {
                    cursor: cursor.next_sequence,
                    oldest,
                });
            }
        }
        Ok(self
            .entries
            .iter()
            .filter(|entry| entry.sequence >= cursor.next_sequence)
            .map(|entry| entry.bytes.clone())
            .collect())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JournalError {
    InvalidCapacity(usize),
    Protocol(ProtocolError),
    WrongOrigin {
        expected: NodeIdentity,
        got: NodeIdentity,
    },
    HistoryGap {
        cursor: u64,
        oldest: u64,
    },
    CursorAhead {
        cursor: u64,
        next: u64,
    },
}

impl From<ProtocolError> for JournalError {
    fn from(value: ProtocolError) -> Self {
        Self::Protocol(value)
    }
}

impl fmt::Display for JournalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCapacity(capacity) => write!(
                f,
                "journal capacity {capacity} is outside 1..={MAX_HISTORY_EVENTS}"
            ),
            Self::Protocol(error) => write!(f, "{error}"),
            Self::WrongOrigin { expected, got } => write!(
                f,
                "cursor origin {got:?} does not match journal origin {expected:?}"
            ),
            Self::HistoryGap { cursor, oldest } => write!(
                f,
                "reconnect cursor {cursor} predates retained history starting at {oldest}"
            ),
            Self::CursorAhead { cursor, next } => write!(
                f,
                "reconnect cursor {cursor} is ahead of sender next sequence {next}"
            ),
        }
    }
}

impl std::error::Error for JournalError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FederatedLearningState {
    pub cursor: u64,
    pub mastery: u16,
    pub xp: u64,
    pub insight: u64,
    pub cipher_parts: u64,
    pub trust_marks: u64,
    pub reputation: u64,
    pub review_schedule: ReviewSchedule,
    pub events: VecDeque<LearningEvent>,
    pub mastery_graph: MasteryState,
    pub interactions: InteractionState,
    pub interaction_events: VecDeque<InteractionEvent>,
}

impl Default for FederatedLearningState {
    fn default() -> Self {
        Self {
            cursor: 0,
            mastery: 0,
            xp: 0,
            insight: 0,
            cipher_parts: 0,
            trust_marks: 0,
            reputation: 0,
            review_schedule: ReviewSchedule::new(),
            events: VecDeque::new(),
            mastery_graph: MasteryState::canonical_genesis(),
            interactions: InteractionState::starter(),
            interaction_events: VecDeque::new(),
        }
    }
}

impl FederatedLearningState {
    fn apply(&mut self, event: &LearningEvent) -> Result<(), Divergence> {
        let expected = self.cursor.saturating_add(1);
        if event.event_sequence != expected {
            return Err(Divergence::LearningSequence {
                expected,
                incoming: event.event_sequence,
            });
        }
        if event.mastery_before != self.mastery {
            return Err(Divergence::LearningMastery {
                local: self.mastery,
                incoming_before: event.mastery_before,
            });
        }

        let mut next = self.clone();
        next.review_schedule
            .apply_learning_event(event)
            .map_err(Divergence::ReviewSchedule)?;
        next.mastery_graph
            .apply_learning_event(
                &MasteryGraph::canonical().expect("canonical mastery graph is valid"),
                event,
            )
            .map_err(Divergence::MasteryGraph)?;
        next.cursor = event.event_sequence;
        next.mastery = event.mastery_after;
        next.xp = next.xp.saturating_add(u64::from(event.xp_delta));
        next.insight = next.insight.saturating_add(u64::from(event.insight_delta));
        next.cipher_parts = next
            .cipher_parts
            .saturating_add(u64::from(event.cipher_parts_delta));
        next.trust_marks = next
            .trust_marks
            .saturating_add(u64::from(event.trust_marks_delta));
        next.reputation = next
            .reputation
            .saturating_add(u64::from(event.reputation_delta));
        next.events.push_back(event.clone());
        while next.events.len() > LEARNING_EVENT_LOG_LIMIT {
            next.events.pop_front();
        }
        *self = next;
        Ok(())
    }

    fn apply_interaction(&mut self, event: &InteractionEvent) -> Result<(), Divergence> {
        let mut next = self.clone();
        let mut trust_marks = u32::try_from(next.trust_marks)
            .map_err(|_| Divergence::TrustMarksOutOfRange(next.trust_marks))?;
        next.interactions
            .apply_event(
                &MasteryGraph::canonical().expect("canonical mastery graph is valid"),
                &mut next.mastery_graph,
                &mut trust_marks,
                event,
            )
            .map_err(Divergence::Interaction)?;
        next.trust_marks = u64::from(trust_marks);
        next.interaction_events.push_back(event.clone());
        while next.interaction_events.len() > MAX_INTERACTION_EVENTS {
            next.interaction_events.pop_front();
        }
        *self = next;
        Ok(())
    }

    pub fn interaction_cursor(&self) -> u64 {
        self.interactions.last_event_sequence()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplicaState {
    pub world: World,
    pub governance: GovernanceState,
    pub learning: BTreeMap<String, FederatedLearningState>,
}

impl ReplicaState {
    pub fn new(world: World, governance: GovernanceState) -> Self {
        Self {
            world,
            governance,
            learning: BTreeMap::new(),
        }
    }

    pub fn starter() -> Self {
        Self::new(World::starter(), GovernanceState::starter())
    }

    fn apply(&mut self, event: &SemanticEvent) -> Result<(), Divergence> {
        match event {
            SemanticEvent::World(event) => {
                self.validate_governance_rule_projection()?;
                let governance_revision = event
                    .governance_revision
                    .ok_or(Divergence::MissingWorldGovernanceProvenance)?;
                let current_governance_revision = self.governance.revision();
                if governance_revision != current_governance_revision {
                    return Err(Divergence::WorldGovernanceRevisionMismatch {
                        claimed: governance_revision,
                        current: current_governance_revision,
                    });
                }
                let historical_rules = self
                    .governance
                    .rules_at_revision(governance_revision)
                    .map_err(Divergence::WorldGovernanceProvenance)?;
                if event.changes.len() > historical_rules.max_edit_cells {
                    return Err(Divergence::WorldPolicyLimit {
                        requested: event.changes.len(),
                        limit: historical_rules.max_edit_cells,
                    });
                }
                if matches!(event.operation, EditOperation::FloodFill { .. })
                    && event.changes.len() > historical_rules.max_fill_cells
                {
                    return Err(Divergence::WorldPolicyLimit {
                        requested: event.changes.len(),
                        limit: historical_rules.max_fill_cells,
                    });
                }
                let mut authorization_world = self.world.clone();
                authorization_world.rules = historical_rules;
                for delta in &event.changes {
                    if !authorization_world.can_actor_edit(&event.actor, delta.coord) {
                        return Err(Divergence::WorldPolicy {
                            actor: event.actor.clone(),
                            coord: delta.coord,
                        });
                    }
                    if !delta.after.def().buildable {
                        return Err(Divergence::WorldMaterial(delta.after));
                    }
                }
                self.world.apply_delta(event).map_err(Divergence::World)
            }
            SemanticEvent::Learning { subject, event } => {
                if !self.learning.contains_key(subject) && self.learning.len() >= MAX_LEARNERS {
                    return Err(Divergence::LearnerCapacity(MAX_LEARNERS));
                }
                let mut learner = self.learning.get(subject).cloned().unwrap_or_default();
                learner.apply(event)?;
                self.learning.insert(subject.clone(), learner);
                Ok(())
            }
            SemanticEvent::Governance(event) => {
                self.validate_governance_rule_projection().and_then(|()| {
                    self.governance
                        .apply_event(event, &mut self.world.rules)
                        .map_err(Divergence::Governance)
                })
            }
            SemanticEvent::Interaction { subject, event } => {
                if !self.learning.contains_key(subject) && self.learning.len() >= MAX_LEARNERS {
                    return Err(Divergence::LearnerCapacity(MAX_LEARNERS));
                }
                let mut learner = self.learning.get(subject).cloned().unwrap_or_default();
                learner.apply_interaction(event)?;
                self.learning.insert(subject.clone(), learner);
                Ok(())
            }
        }
    }

    fn validate_governance_rule_projection(&self) -> Result<(), Divergence> {
        let revision = self.governance.revision();
        let authorized = self
            .governance
            .rules_at_revision(revision)
            .map_err(Divergence::WorldGovernanceProvenance)?;
        if self.world.rules != authorized {
            return Err(Divergence::GovernanceRuleProjection { revision });
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Divergence {
    World(DeltaError),
    MissingWorldGovernanceProvenance,
    WorldGovernanceProvenance(GovernanceError),
    WorldGovernanceRevisionMismatch { claimed: u64, current: u64 },
    GovernanceRuleProjection { revision: u64 },
    WorldPolicy { actor: String, coord: Coord },
    WorldPolicyLimit { requested: usize, limit: usize },
    WorldMaterial(MaterialId),
    LearningSequence { expected: u64, incoming: u64 },
    LearningMastery { local: u16, incoming_before: u16 },
    LearnerCapacity(usize),
    ReviewSchedule(ReviewScheduleError),
    MasteryGraph(MasteryReplayError),
    Interaction(InteractionError),
    TrustMarksOutOfRange(u64),
    Governance(GovernanceError),
    StateOutsideTransportLineage,
}

impl fmt::Display for Divergence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::World(error) => write!(f, "world divergence: {error}"),
            Self::MissingWorldGovernanceProvenance => write!(
                f,
                "world divergence: edit has no governance authorization revision"
            ),
            Self::WorldGovernanceProvenance(error) => write!(
                f,
                "world divergence: governance authorization provenance is invalid: {error}"
            ),
            Self::WorldGovernanceRevisionMismatch { claimed, current } => write!(
                f,
                "world divergence: edit claims governance revision {claimed} but accepted history is at revision {current}"
            ),
            Self::GovernanceRuleProjection { revision } => write!(
                f,
                "governance divergence: projected world rules contradict governance revision {revision}"
            ),
            Self::WorldPolicy { actor, coord } => write!(f, "world divergence: actor '{actor}' is not authorized at {},{}", coord.x, coord.y),
            Self::WorldPolicyLimit { requested, limit } => write!(f, "world divergence: event touches {requested} cells but authorized rule limit is {limit}"),
            Self::WorldMaterial(material) => write!(f, "world divergence: {} is not remotely buildable", material.def().key),
            Self::LearningSequence { expected, incoming } => write!(f, "learning divergence: expected event {expected}, got {incoming}"),
            Self::LearningMastery { local, incoming_before } => write!(f, "learning divergence: local mastery {local} does not match incoming precondition {incoming_before}"),
            Self::LearnerCapacity(limit) => write!(f, "learning divergence: learner capacity {limit} exceeded"),
            Self::ReviewSchedule(error) => write!(f, "learning review divergence: {error}"),
            Self::MasteryGraph(error) => write!(f, "mastery graph divergence: {error}"),
            Self::Interaction(error) => write!(f, "interaction divergence: {error}"),
            Self::TrustMarksOutOfRange(value) => write!(f, "interaction divergence: trust-mark authority {value} exceeds bounded u32 interaction range"),
            Self::Governance(error) => write!(f, "governance divergence: {error}"),
            Self::StateOutsideTransportLineage => write!(
                f,
                "replica semantic state changed outside the accepted transport lineage"
            ),
        }
    }
}

impl std::error::Error for Divergence {}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct InboxState {
    next_sequence: u64,
    pending: BTreeMap<u64, EventEnvelope>,
    lineage_hash: u64,
}

impl InboxState {
    fn fresh() -> Self {
        Self {
            next_sequence: 1,
            pending: BTreeMap::new(),
            lineage_hash: LINEAGE_SEED,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReceiveCounters {
    pub packets_received: u64,
    pub bytes_received: u64,
    pub events_applied: u64,
    pub packets_buffered: u64,
    pub duplicates: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiveDisposition {
    Applied { events: usize },
    Buffered { waiting_for: u64 },
    Duplicate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplicaReceiver {
    pub state: ReplicaState,
    allowed_origins: BTreeSet<NodeIdentity>,
    inboxes: BTreeMap<NodeIdentity, InboxState>,
    halted: Option<Divergence>,
    counters: ReceiveCounters,
}

impl ReplicaReceiver {
    pub fn new<I>(state: ReplicaState, allowed_origins: I) -> Self
    where
        I: IntoIterator<Item = NodeIdentity>,
    {
        Self {
            state,
            allowed_origins: allowed_origins.into_iter().collect(),
            inboxes: BTreeMap::new(),
            halted: None,
            counters: ReceiveCounters::default(),
        }
    }

    pub fn cursor(&self, origin: NodeIdentity) -> Result<ReconnectCursor, ReceiveError> {
        if !self.allowed_origins.contains(&origin) {
            return Err(ReceiveError::UnknownOrigin(origin));
        }
        Ok(ReconnectCursor {
            origin,
            next_sequence: self
                .inboxes
                .get(&origin)
                .map(|inbox| inbox.next_sequence)
                .unwrap_or(1),
        })
    }

    pub const fn counters(&self) -> ReceiveCounters {
        self.counters
    }

    pub fn halted(&self) -> Option<&Divergence> {
        self.halted.as_ref()
    }

    pub fn receive(&mut self, bytes: &[u8]) -> Result<ReceiveDisposition, ReceiveError> {
        if let Some(divergence) = self.halted.clone() {
            return Err(ReceiveError::Halted(divergence));
        }
        self.counters.packets_received = self.counters.packets_received.saturating_add(1);
        self.counters.bytes_received = self
            .counters
            .bytes_received
            .saturating_add(bytes.len() as u64);
        let envelope = EventEnvelope::decode(bytes).map_err(ReceiveError::Protocol)?;
        let origin = envelope.event_id.origin;
        if !self.allowed_origins.contains(&origin) {
            return Err(ReceiveError::UnknownOrigin(origin));
        }

        let inbox = self.inboxes.entry(origin).or_insert_with(InboxState::fresh);
        let sequence = envelope.event_id.sequence;
        if sequence < inbox.next_sequence || inbox.pending.contains_key(&sequence) {
            self.counters.duplicates = self.counters.duplicates.saturating_add(1);
            return Ok(ReceiveDisposition::Duplicate);
        }
        if sequence > inbox.next_sequence {
            if inbox.pending.len() >= MAX_PENDING_EVENTS {
                return Err(ReceiveError::PendingLimit {
                    origin,
                    limit: MAX_PENDING_EVENTS,
                });
            }
            inbox.pending.insert(sequence, envelope);
            self.counters.packets_buffered = self.counters.packets_buffered.saturating_add(1);
            return Ok(ReceiveDisposition::Buffered {
                waiting_for: inbox.next_sequence,
            });
        }

        let mut applied = 0_usize;
        let mut current = envelope;
        loop {
            let lineage_bytes = current.encode().map_err(ReceiveError::Protocol)?;
            if let Err(divergence) = self.state.apply(&current.event) {
                self.halted = Some(divergence.clone());
                return Err(ReceiveError::Divergence(divergence));
            }
            applied += 1;
            self.counters.events_applied = self.counters.events_applied.saturating_add(1);
            let inbox = self.inboxes.get_mut(&origin).expect("origin inbox exists");
            inbox.lineage_hash = lineage_step(inbox.lineage_hash, &lineage_bytes);
            inbox.next_sequence = inbox.next_sequence.saturating_add(1);
            let next = inbox.next_sequence;
            let Some(pending) = inbox.pending.remove(&next) else {
                break;
            };
            current = pending;
        }
        Ok(ReceiveDisposition::Applied { events: applied })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiveError {
    Protocol(ProtocolError),
    UnknownOrigin(NodeIdentity),
    PendingLimit { origin: NodeIdentity, limit: usize },
    Divergence(Divergence),
    Halted(Divergence),
}

impl fmt::Display for ReceiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Protocol(error) => write!(f, "protocol rejection: {error}"),
            Self::UnknownOrigin(origin) => write!(f, "untrusted federation origin {origin:?}"),
            Self::PendingLimit { origin, limit } => write!(
                f,
                "pending reorder buffer for {origin:?} exceeded {limit} events"
            ),
            Self::Divergence(error) => write!(f, "replica halted on divergence: {error}"),
            Self::Halted(error) => write!(f, "replica remains halted after divergence: {error}"),
        }
    }
}

impl std::error::Error for ReceiveError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkAction {
    Deliver,
    Drop,
    Duplicate,
    Hold,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BandwidthCounters {
    pub semantic_messages_sent: u64,
    pub semantic_bytes_sent: u64,
    pub semantic_messages_delivered: u64,
    pub semantic_bytes_delivered: u64,
    pub messages_dropped: u64,
    pub duplicate_deliveries: u64,
    pub rendered_frame_bytes_sent: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeterministicLink {
    held: VecDeque<Vec<u8>>,
    counters: BandwidthCounters,
}

impl DeterministicLink {
    pub fn send(&mut self, packet: Vec<u8>, action: LinkAction) -> Vec<Vec<u8>> {
        self.counters.semantic_messages_sent =
            self.counters.semantic_messages_sent.saturating_add(1);
        self.counters.semantic_bytes_sent = self
            .counters
            .semantic_bytes_sent
            .saturating_add(packet.len() as u64);
        match action {
            LinkAction::Deliver => self.deliver_one(packet),
            LinkAction::Drop => {
                self.counters.messages_dropped = self.counters.messages_dropped.saturating_add(1);
                Vec::new()
            }
            LinkAction::Duplicate => {
                self.counters.duplicate_deliveries =
                    self.counters.duplicate_deliveries.saturating_add(1);
                let second = packet.clone();
                let mut out = self.deliver_one(packet);
                out.extend(self.deliver_one(second));
                out
            }
            LinkAction::Hold => {
                self.held.push_back(packet);
                Vec::new()
            }
        }
    }

    pub fn release_held(&mut self) -> Vec<Vec<u8>> {
        let mut out = Vec::with_capacity(self.held.len());
        while let Some(packet) = self.held.pop_front() {
            out.extend(self.deliver_one(packet));
        }
        out
    }

    pub const fn counters(&self) -> BandwidthCounters {
        self.counters
    }

    fn deliver_one(&mut self, packet: Vec<u8>) -> Vec<Vec<u8>> {
        self.counters.semantic_messages_delivered =
            self.counters.semantic_messages_delivered.saturating_add(1);
        self.counters.semantic_bytes_delivered = self
            .counters
            .semantic_bytes_delivered
            .saturating_add(packet.len() as u64);
        vec![packet]
    }
}

fn validate_semantic_event(
    version: u8,
    origin: NodeIdentity,
    event: &SemanticEvent,
) -> Result<(), ProtocolError> {
    match event {
        SemanticEvent::World(event) => {
            if event.event_id.node != origin.node {
                return Err(ProtocolError::IdentityMismatch {
                    envelope_node: origin.node,
                    event_node: event.event_id.node,
                });
            }
            validate_string("actor", &event.actor, MAX_ACTOR_BYTES)?;
            if event.actor.is_empty() {
                return Err(ProtocolError::Malformed("world event actor is empty"));
            }
            if event.changes.is_empty() {
                return Err(ProtocolError::Malformed("world event has no cell deltas"));
            }
            if event.changes.len() > MAX_CELL_DELTAS {
                return Err(ProtocolError::TooManyCellDeltas {
                    count: event.changes.len(),
                    limit: MAX_CELL_DELTAS,
                });
            }
            if event.revision != event.base_revision.saturating_add(1) {
                return Err(ProtocolError::Malformed(
                    "world revisions are not consecutive",
                ));
            }
            match (version, event.governance_revision) {
                (PROTOCOL_VERSION, Some(_)) | (LEGACY_PROTOCOL_VERSION, None) => {}
                (PROTOCOL_VERSION, None) => {
                    return Err(ProtocolError::Malformed(
                        "world event is missing governance authorization provenance",
                    ));
                }
                (LEGACY_PROTOCOL_VERSION, Some(_)) => {
                    return Err(ProtocolError::Malformed(
                        "legacy world event unexpectedly carries governance provenance",
                    ));
                }
                _ => return Err(ProtocolError::UnsupportedVersion(version)),
            }
            let mut seen = BTreeSet::new();
            for delta in &event.changes {
                if delta.before == delta.after {
                    return Err(ProtocolError::Malformed(
                        "world cell delta has no state change",
                    ));
                }
                if !seen.insert(delta.coord) {
                    return Err(ProtocolError::Malformed("world event repeats a cell"));
                }
            }
        }
        SemanticEvent::Learning { subject, event } => {
            validate_string("learning subject", subject, MAX_SUBJECT_BYTES)?;
            if subject.is_empty() {
                return Err(ProtocolError::Malformed("learning subject is empty"));
            }
            if event.event_sequence == 0 {
                return Err(ProtocolError::Malformed(
                    "learning sequence must start at one",
                ));
            }
            if usize::from(event.stage_index) >= QUEST_STAGE_COUNT {
                return Err(ProtocolError::Malformed("learning stage is out of range"));
            }
            if event.score > 100 || event.confidence > 100 {
                return Err(ProtocolError::Malformed(
                    "learning score/confidence exceeds 100",
                ));
            }
            if event.mastery_before > 10_000
                || event.mastery_after > 10_000
                || event.mastery_after < event.mastery_before
            {
                return Err(ProtocolError::Malformed(
                    "learning mastery transition is invalid",
                ));
            }
        }
        SemanticEvent::Interaction { subject, event } => {
            validate_string("interaction subject", subject, MAX_SUBJECT_BYTES)?;
            if subject.is_empty() {
                return Err(ProtocolError::Malformed("interaction subject is empty"));
            }
            validate_interaction_event(subject, event)?;
        }
        SemanticEvent::Governance(event) => {
            if event.event_sequence == 0 || event.proposal_id.0 == 0 {
                return Err(ProtocolError::Malformed(
                    "governance identifiers must start at one",
                ));
            }
            if event.revision != event.base_revision.saturating_add(1) {
                return Err(ProtocolError::Malformed(
                    "governance revisions are not consecutive",
                ));
            }
            validate_rule_change(event.change)?;
            validate_tally(event.tally)?;
        }
    }
    Ok(())
}

fn validate_string(field: &'static str, value: &str, limit: usize) -> Result<(), ProtocolError> {
    if value.len() > limit {
        return Err(ProtocolError::StringTooLong {
            field,
            size: value.len(),
            limit,
        });
    }
    Ok(())
}

fn validate_rule_change(change: RuleChange) -> Result<(), ProtocolError> {
    match change {
        RuleChange::MaxEditCells(value) | RuleChange::MaxFillCells(value)
            if !(1..=4096).contains(&value) =>
        {
            Err(ProtocolError::Malformed(
                "governance cell limit is outside 1..=4096",
            ))
        }
        RuleChange::ProtectedMargin(value) if !(0..=8).contains(&value) => Err(
            ProtocolError::Malformed("governance protected margin is outside 0..=8"),
        ),
        _ => Ok(()),
    }
}

fn validate_tally(tally: Tally) -> Result<(), ProtocolError> {
    if tally
        .yes
        .saturating_add(tally.no)
        .saturating_add(tally.abstain)
        > tally.eligible
    {
        return Err(ProtocolError::Malformed(
            "governance tally exceeds electorate",
        ));
    }
    if tally.quorum == 0 || tally.quorum > tally.eligible {
        return Err(ProtocolError::Malformed("governance quorum is invalid"));
    }
    Ok(())
}

fn encode_semantic_event(version: u8, event: &SemanticEvent) -> Result<Vec<u8>, ProtocolError> {
    let mut out = Vec::new();
    match event {
        SemanticEvent::World(event) => encode_world_event(&mut out, version, event)?,
        SemanticEvent::Learning { subject, event } => {
            put_short_string(&mut out, "learning subject", subject, MAX_SUBJECT_BYTES)?;
            encode_learning_event(&mut out, event);
        }
        SemanticEvent::Governance(event) => encode_governance_event(&mut out, event)?,
        SemanticEvent::Interaction { subject, event } => {
            put_short_string(&mut out, "interaction subject", subject, MAX_SUBJECT_BYTES)?;
            encode_interaction_event(&mut out, event)?;
        }
    }
    Ok(out)
}

fn decode_semantic_event(
    version: u8,
    kind: u8,
    payload: &[u8],
) -> Result<SemanticEvent, ProtocolError> {
    let mut reader = Reader::new(payload);
    let event = match kind {
        1 => SemanticEvent::World(decode_world_event(&mut reader, version)?),
        2 => {
            let subject = reader.short_string("learning subject", MAX_SUBJECT_BYTES)?;
            let event = decode_learning_event(&mut reader)?;
            SemanticEvent::Learning { subject, event }
        }
        3 => SemanticEvent::Governance(decode_governance_event(&mut reader)?),
        4 => {
            let subject = reader.short_string("interaction subject", MAX_SUBJECT_BYTES)?;
            let event = decode_interaction_event(&mut reader)?;
            SemanticEvent::Interaction { subject, event }
        }
        other => {
            return Err(ProtocolError::InvalidTag {
                field: "semantic event kind",
                value: u64::from(other),
            })
        }
    };
    if !reader.is_empty() {
        return Err(ProtocolError::TrailingBytes);
    }
    Ok(event)
}

fn encode_world_event(
    out: &mut Vec<u8>,
    version: u8,
    event: &EditEvent,
) -> Result<(), ProtocolError> {
    out.extend_from_slice(&event.event_id.node.to_le_bytes());
    out.extend_from_slice(&event.event_id.sequence.to_le_bytes());
    put_short_string(out, "actor", &event.actor, MAX_ACTOR_BYTES)?;
    out.extend_from_slice(&event.base_revision.to_le_bytes());
    out.extend_from_slice(&event.revision.to_le_bytes());
    encode_operation(out, &event.operation);
    let count = u16::try_from(event.changes.len())
        .map_err(|_| ProtocolError::IntegerOverflow("cell delta count"))?;
    out.extend_from_slice(&count.to_le_bytes());
    for delta in &event.changes {
        encode_coord(out, delta.coord);
        out.extend_from_slice(&material_tag(delta.before).to_le_bytes());
        out.extend_from_slice(&material_tag(delta.after).to_le_bytes());
    }
    match version {
        PROTOCOL_VERSION => out.extend_from_slice(
            &event
                .governance_revision
                .ok_or(ProtocolError::Malformed(
                    "world event is missing governance authorization provenance",
                ))?
                .to_le_bytes(),
        ),
        LEGACY_PROTOCOL_VERSION if event.governance_revision.is_none() => {}
        LEGACY_PROTOCOL_VERSION => {
            return Err(ProtocolError::Malformed(
                "legacy world event unexpectedly carries governance provenance",
            ));
        }
        _ => return Err(ProtocolError::UnsupportedVersion(version)),
    }
    Ok(())
}

fn decode_world_event(reader: &mut Reader<'_>, version: u8) -> Result<EditEvent, ProtocolError> {
    let event_id = EventId {
        node: reader.u32()?,
        sequence: reader.u64()?,
    };
    let actor = reader.short_string("actor", MAX_ACTOR_BYTES)?;
    let base_revision = reader.u64()?;
    let revision = reader.u64()?;
    let operation = decode_operation(reader)?;
    let count = usize::from(reader.u16()?);
    if count > MAX_CELL_DELTAS {
        return Err(ProtocolError::TooManyCellDeltas {
            count,
            limit: MAX_CELL_DELTAS,
        });
    }
    let mut changes = Vec::with_capacity(count);
    for _ in 0..count {
        changes.push(CellDelta {
            coord: decode_coord(reader)?,
            before: decode_material(reader.u16()?)?,
            after: decode_material(reader.u16()?)?,
        });
    }
    let governance_revision = match version {
        PROTOCOL_VERSION => Some(reader.u64()?),
        LEGACY_PROTOCOL_VERSION => None,
        _ => return Err(ProtocolError::UnsupportedVersion(version)),
    };
    Ok(EditEvent {
        event_id,
        actor,
        base_revision,
        revision,
        governance_revision,
        operation,
        changes,
    })
}

fn encode_operation(out: &mut Vec<u8>, operation: &EditOperation) {
    match *operation {
        EditOperation::Set { coord, material } => {
            out.push(0);
            encode_coord(out, coord);
            out.extend_from_slice(&material_tag(material).to_le_bytes());
        }
        EditOperation::Line {
            start,
            end,
            material,
        } => {
            out.push(1);
            encode_coord(out, start);
            encode_coord(out, end);
            out.extend_from_slice(&material_tag(material).to_le_bytes());
        }
        EditOperation::Rectangle {
            a,
            b,
            material,
            filled,
        } => {
            out.push(2);
            encode_coord(out, a);
            encode_coord(out, b);
            out.extend_from_slice(&material_tag(material).to_le_bytes());
            out.push(u8::from(filled));
        }
        EditOperation::FloodFill { start, material } => {
            out.push(3);
            encode_coord(out, start);
            out.extend_from_slice(&material_tag(material).to_le_bytes());
        }
        EditOperation::Stamp { origin, stamp } => {
            out.push(4);
            encode_coord(out, origin);
            out.push(stamp_tag(stamp));
        }
    }
}

fn decode_operation(reader: &mut Reader<'_>) -> Result<EditOperation, ProtocolError> {
    match reader.u8()? {
        0 => Ok(EditOperation::Set {
            coord: decode_coord(reader)?,
            material: decode_material(reader.u16()?)?,
        }),
        1 => Ok(EditOperation::Line {
            start: decode_coord(reader)?,
            end: decode_coord(reader)?,
            material: decode_material(reader.u16()?)?,
        }),
        2 => Ok(EditOperation::Rectangle {
            a: decode_coord(reader)?,
            b: decode_coord(reader)?,
            material: decode_material(reader.u16()?)?,
            filled: decode_bool(reader.u8()?, "rectangle filled")?,
        }),
        3 => Ok(EditOperation::FloodFill {
            start: decode_coord(reader)?,
            material: decode_material(reader.u16()?)?,
        }),
        4 => Ok(EditOperation::Stamp {
            origin: decode_coord(reader)?,
            stamp: decode_stamp(reader.u8()?)?,
        }),
        value => Err(ProtocolError::InvalidTag {
            field: "edit operation",
            value: u64::from(value),
        }),
    }
}

fn encode_learning_event(out: &mut Vec<u8>, event: &LearningEvent) {
    out.extend_from_slice(&event.event_sequence.to_le_bytes());
    out.push(quest_tag(event.quest));
    out.push(event.stage_index);
    out.push(event.score);
    out.push(event.confidence);
    out.extend_from_slice(&event.mastery_before.to_le_bytes());
    out.extend_from_slice(&event.mastery_after.to_le_bytes());
    out.extend_from_slice(&event.xp_delta.to_le_bytes());
    out.extend_from_slice(&event.insight_delta.to_le_bytes());
    out.extend_from_slice(&event.cipher_parts_delta.to_le_bytes());
    out.extend_from_slice(&event.trust_marks_delta.to_le_bytes());
    out.extend_from_slice(&event.reputation_delta.to_le_bytes());
    let flags = u8::from(event.advanced) | (u8::from(event.quest_completed) << 1);
    out.push(flags);
}

fn decode_learning_event(reader: &mut Reader<'_>) -> Result<LearningEvent, ProtocolError> {
    let event_sequence = reader.u64()?;
    let quest = decode_quest(reader.u8()?)?;
    let stage_index = reader.u8()?;
    let score = reader.u8()?;
    let confidence = reader.u8()?;
    let mastery_before = reader.u16()?;
    let mastery_after = reader.u16()?;
    let xp_delta = reader.u32()?;
    let insight_delta = reader.u32()?;
    let cipher_parts_delta = reader.u32()?;
    let trust_marks_delta = reader.u32()?;
    let reputation_delta = reader.u32()?;
    let flags = reader.u8()?;
    if flags & !0b11 != 0 {
        return Err(ProtocolError::Malformed("learning event has unknown flags"));
    }
    Ok(LearningEvent {
        event_sequence,
        quest,
        stage_index,
        score,
        confidence,
        mastery_before,
        mastery_after,
        xp_delta,
        insight_delta,
        cipher_parts_delta,
        trust_marks_delta,
        reputation_delta,
        advanced: flags & 1 != 0,
        quest_completed: flags & 2 != 0,
    })
}

fn validate_interaction_event(
    subject: &str,
    event: &InteractionEvent,
) -> Result<(), ProtocolError> {
    validate_string(
        "interaction actor",
        &event.actor,
        MAX_INTERACTION_ACTOR_BYTES,
    )?;
    if event.actor.is_empty() || event.actor != subject {
        return Err(ProtocolError::Malformed(
            "interaction actor must equal non-empty subject",
        ));
    }
    if event.event_sequence == 0 {
        return Err(ProtocolError::Malformed(
            "interaction sequence must start at one",
        ));
    }
    let definition = entity_definition(event.entity);
    if !within_entity_radius(event.actor_coord, definition) {
        return Err(ProtocolError::Malformed(
            "interaction actor coordinate is outside entity radius",
        ));
    }
    if let Some(node) = event.synthesis_completion {
        if MasteryGraph::canonical()
            .expect("canonical mastery graph is valid")
            .node(node)
            .is_none()
        {
            return Err(ProtocolError::InvalidTag {
                field: "mastery node",
                value: u64::from(node.0),
            });
        }
    }
    let valid = match (event.entity, event.prior_state, event.new_state) {
        (
            SemanticEntityId::SwitchboardKeeper,
            SemanticEntityState::KeeperWaiting,
            SemanticEntityState::KeeperAuthorized,
        ) => {
            event.synthesis_completion == Some(SYNTH_VERIFIABLE_PUBLICATION)
                && event.trust_marks_before == event.trust_marks_after
        }
        (
            SemanticEntityId::ProvenanceRelay,
            SemanticEntityState::RelayDormant,
            SemanticEntityState::RelayPrepared,
        ) => {
            event.synthesis_completion.is_none()
                && event.trust_marks_before == event.trust_marks_after
        }
        (
            SemanticEntityId::ProvenanceRelay,
            SemanticEntityState::RelayPrepared,
            SemanticEntityState::RelayAttested,
        ) => {
            event.synthesis_completion == Some(SYNTH_CONTEXTUAL_TRUST)
                && event.trust_marks_before.checked_sub(1) == Some(event.trust_marks_after)
        }
        _ => false,
    };
    if !valid {
        return Err(ProtocolError::Malformed(
            "interaction state/resource transition is invalid",
        ));
    }
    Ok(())
}

fn encode_interaction_event(
    out: &mut Vec<u8>,
    event: &InteractionEvent,
) -> Result<(), ProtocolError> {
    out.extend_from_slice(&event.event_sequence.to_le_bytes());
    out.push(entity_tag(event.entity));
    put_short_string(
        out,
        "interaction actor",
        &event.actor,
        MAX_INTERACTION_ACTOR_BYTES,
    )?;
    encode_coord(out, event.actor_coord);
    out.push(entity_state_tag(event.prior_state));
    out.push(entity_state_tag(event.new_state));
    let synthesis = event.synthesis_completion.map_or(0, |node| node.0);
    out.extend_from_slice(&synthesis.to_le_bytes());
    out.extend_from_slice(&event.trust_marks_before.to_le_bytes());
    out.extend_from_slice(&event.trust_marks_after.to_le_bytes());
    Ok(())
}

fn decode_interaction_event(reader: &mut Reader<'_>) -> Result<InteractionEvent, ProtocolError> {
    let event_sequence = reader.u64()?;
    let entity = decode_entity(reader.u8()?)?;
    let actor = reader.short_string("interaction actor", MAX_INTERACTION_ACTOR_BYTES)?;
    let actor_coord = decode_coord(reader)?;
    let prior_state = decode_entity_state(reader.u8()?)?;
    let new_state = decode_entity_state(reader.u8()?)?;
    let synthesis_raw = reader.u16()?;
    let synthesis_completion = if synthesis_raw == 0 {
        None
    } else {
        let node = MasteryNodeId(synthesis_raw);
        if MasteryGraph::canonical()
            .expect("canonical mastery graph is valid")
            .node(node)
            .is_none()
        {
            return Err(ProtocolError::InvalidTag {
                field: "mastery node",
                value: u64::from(synthesis_raw),
            });
        }
        Some(node)
    };
    Ok(InteractionEvent {
        event_sequence,
        entity,
        actor,
        actor_coord,
        prior_state,
        new_state,
        synthesis_completion,
        trust_marks_before: reader.u32()?,
        trust_marks_after: reader.u32()?,
    })
}

const fn entity_tag(entity: SemanticEntityId) -> u8 {
    entity as u8
}

fn decode_entity(value: u8) -> Result<SemanticEntityId, ProtocolError> {
    match value {
        1 => Ok(SemanticEntityId::SwitchboardKeeper),
        2 => Ok(SemanticEntityId::ProvenanceRelay),
        value => Err(ProtocolError::InvalidTag {
            field: "semantic entity",
            value: u64::from(value),
        }),
    }
}

const fn entity_state_tag(state: SemanticEntityState) -> u8 {
    state as u8
}

fn decode_entity_state(value: u8) -> Result<SemanticEntityState, ProtocolError> {
    match value {
        1 => Ok(SemanticEntityState::KeeperWaiting),
        2 => Ok(SemanticEntityState::KeeperAuthorized),
        10 => Ok(SemanticEntityState::RelayDormant),
        11 => Ok(SemanticEntityState::RelayPrepared),
        12 => Ok(SemanticEntityState::RelayAttested),
        value => Err(ProtocolError::InvalidTag {
            field: "semantic entity state",
            value: u64::from(value),
        }),
    }
}

fn encode_governance_event(
    out: &mut Vec<u8>,
    event: &GovernanceEvent,
) -> Result<(), ProtocolError> {
    out.extend_from_slice(&event.event_sequence.to_le_bytes());
    out.extend_from_slice(&event.proposal_id.0.to_le_bytes());
    out.extend_from_slice(&event.base_revision.to_le_bytes());
    out.extend_from_slice(&event.revision.to_le_bytes());
    encode_rule_change(out, event.change)?;
    out.push(u8::from(event.accepted));
    for value in [
        event.tally.yes,
        event.tally.no,
        event.tally.abstain,
        event.tally.eligible,
        event.tally.quorum,
    ] {
        let value =
            u32::try_from(value).map_err(|_| ProtocolError::IntegerOverflow("governance tally"))?;
        out.extend_from_slice(&value.to_le_bytes());
    }
    Ok(())
}

fn decode_governance_event(reader: &mut Reader<'_>) -> Result<GovernanceEvent, ProtocolError> {
    let event_sequence = reader.u64()?;
    let proposal_id = ProposalId(reader.u64()?);
    let base_revision = reader.u64()?;
    let revision = reader.u64()?;
    let change = decode_rule_change(reader)?;
    let accepted = decode_bool(reader.u8()?, "governance accepted")?;
    let tally = Tally {
        yes: reader.u32()? as usize,
        no: reader.u32()? as usize,
        abstain: reader.u32()? as usize,
        eligible: reader.u32()? as usize,
        quorum: reader.u32()? as usize,
    };
    Ok(GovernanceEvent {
        event_sequence,
        proposal_id,
        base_revision,
        revision,
        change,
        accepted,
        tally,
    })
}

fn encode_rule_change(out: &mut Vec<u8>, change: RuleChange) -> Result<(), ProtocolError> {
    match change {
        RuleChange::MaxEditCells(value) => {
            out.push(0);
            let value = u32::try_from(value)
                .map_err(|_| ProtocolError::IntegerOverflow("max edit cells"))?;
            out.extend_from_slice(&value.to_le_bytes());
        }
        RuleChange::MaxFillCells(value) => {
            out.push(1);
            let value = u32::try_from(value)
                .map_err(|_| ProtocolError::IntegerOverflow("max fill cells"))?;
            out.extend_from_slice(&value.to_le_bytes());
        }
        RuleChange::ProtectedMargin(value) => {
            out.push(2);
            out.extend_from_slice(&value.to_le_bytes());
        }
        RuleChange::PublicBuild(value) => {
            out.push(3);
            out.push(u8::from(value));
        }
    }
    Ok(())
}

fn decode_rule_change(reader: &mut Reader<'_>) -> Result<RuleChange, ProtocolError> {
    match reader.u8()? {
        0 => Ok(RuleChange::MaxEditCells(reader.u32()? as usize)),
        1 => Ok(RuleChange::MaxFillCells(reader.u32()? as usize)),
        2 => Ok(RuleChange::ProtectedMargin(reader.i32()?)),
        3 => Ok(RuleChange::PublicBuild(decode_bool(
            reader.u8()?,
            "public build",
        )?)),
        value => Err(ProtocolError::InvalidTag {
            field: "governance rule change",
            value: u64::from(value),
        }),
    }
}

fn encode_coord(out: &mut Vec<u8>, coord: Coord) {
    out.extend_from_slice(&coord.x.to_le_bytes());
    out.extend_from_slice(&coord.y.to_le_bytes());
}

fn decode_coord(reader: &mut Reader<'_>) -> Result<Coord, ProtocolError> {
    Ok(Coord::new(reader.i32()?, reader.i32()?))
}

fn material_tag(material: MaterialId) -> u16 {
    match material {
        MaterialId::Concrete => 1,
        MaterialId::Brick => 2,
        MaterialId::InkWall => 3,
        MaterialId::Crate => 4,
        MaterialId::NeonGrid => 5,
        MaterialId::StudyMat => 6,
        MaterialId::ArchiveSteel => 7,
        MaterialId::CipherGlass => 8,
    }
}

fn decode_material(value: u16) -> Result<MaterialId, ProtocolError> {
    match value {
        1 => Ok(MaterialId::Concrete),
        2 => Ok(MaterialId::Brick),
        3 => Ok(MaterialId::InkWall),
        4 => Ok(MaterialId::Crate),
        5 => Ok(MaterialId::NeonGrid),
        6 => Ok(MaterialId::StudyMat),
        7 => Ok(MaterialId::ArchiveSteel),
        8 => Ok(MaterialId::CipherGlass),
        value => Err(ProtocolError::InvalidTag {
            field: "material",
            value: u64::from(value),
        }),
    }
}

fn stamp_tag(stamp: StampId) -> u8 {
    match stamp {
        StampId::CypherCorner => 0,
        StampId::StudyNook => 1,
        StampId::TrustSigil => 2,
    }
}

fn decode_stamp(value: u8) -> Result<StampId, ProtocolError> {
    match value {
        0 => Ok(StampId::CypherCorner),
        1 => Ok(StampId::StudyNook),
        2 => Ok(StampId::TrustSigil),
        value => Err(ProtocolError::InvalidTag {
            field: "stamp",
            value: u64::from(value),
        }),
    }
}

fn quest_tag(quest: QuestId) -> u8 {
    match quest {
        QuestId::RsaWorkshop => 0,
        QuestId::ElGamalRelay => 1,
        QuestId::PublicKeySynthesis => 2,
        QuestId::InstitutionalReasoning => 3,
    }
}

fn decode_quest(value: u8) -> Result<QuestId, ProtocolError> {
    match value {
        0 => Ok(QuestId::RsaWorkshop),
        1 => Ok(QuestId::ElGamalRelay),
        2 => Ok(QuestId::PublicKeySynthesis),
        3 => Ok(QuestId::InstitutionalReasoning),
        value => Err(ProtocolError::InvalidTag {
            field: "quest",
            value: u64::from(value),
        }),
    }
}

fn decode_bool(value: u8, field: &'static str) -> Result<bool, ProtocolError> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        value => Err(ProtocolError::InvalidTag {
            field,
            value: u64::from(value),
        }),
    }
}

fn put_short_string(
    out: &mut Vec<u8>,
    field: &'static str,
    value: &str,
    limit: usize,
) -> Result<(), ProtocolError> {
    validate_string(field, value, limit)?;
    let len = u8::try_from(value.len()).map_err(|_| ProtocolError::IntegerOverflow(field))?;
    out.push(len);
    out.extend_from_slice(value.as_bytes());
    Ok(())
}

fn fnv1a32_parts(first: &[u8], second: &[u8]) -> u32 {
    let mut hash = 0x811c9dc5_u32;
    for byte in first.iter().chain(second) {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(0x01000193);
    }
    hash
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn is_empty(&self) -> bool {
        self.offset == self.bytes.len()
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], ProtocolError> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or(ProtocolError::IntegerOverflow("reader offset"))?;
        let out = self
            .bytes
            .get(self.offset..end)
            .ok_or(ProtocolError::Truncated)?;
        self.offset = end;
        Ok(out)
    }

    fn u8(&mut self) -> Result<u8, ProtocolError> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, ProtocolError> {
        Ok(u16::from_le_bytes(
            self.take(2)?.try_into().expect("fixed slice"),
        ))
    }

    fn u32(&mut self) -> Result<u32, ProtocolError> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("fixed slice"),
        ))
    }

    fn i32(&mut self) -> Result<i32, ProtocolError> {
        Ok(i32::from_le_bytes(
            self.take(4)?.try_into().expect("fixed slice"),
        ))
    }

    fn u64(&mut self) -> Result<u64, ProtocolError> {
        Ok(u64::from_le_bytes(
            self.take(8)?.try_into().expect("fixed slice"),
        ))
    }

    fn short_string(&mut self, field: &'static str, limit: usize) -> Result<String, ProtocolError> {
        let len = usize::from(self.u8()?);
        if len > limit {
            return Err(ProtocolError::StringTooLong {
                field,
                size: len,
                limit,
            });
        }
        let bytes = self.take(len)?;
        let value = std::str::from_utf8(bytes)
            .map_err(|_| ProtocolError::Malformed("string field is not UTF-8"))?;
        Ok(value.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn learning_event(sequence: u64, before: u16, after: u16) -> LearningEvent {
        LearningEvent {
            event_sequence: sequence,
            quest: QuestId::RsaWorkshop,
            stage_index: 0,
            score: 80,
            confidence: 75,
            mastery_before: before,
            mastery_after: after,
            xp_delta: 80,
            insight_delta: 4,
            cipher_parts_delta: 1,
            trust_marks_delta: 0,
            reputation_delta: 0,
            advanced: true,
            quest_completed: false,
        }
    }

    #[test]
    fn envelope_round_trip_and_checksum_are_strict() {
        let origin = NodeIdentity::new(7, 1);
        let envelope = EventEnvelope::new(
            TransportEventId {
                origin,
                sequence: 9,
            },
            SemanticEvent::Learning {
                subject: "learner".into(),
                event: learning_event(1, 0, 2_000),
            },
        )
        .unwrap();
        let encoded = envelope.encode().unwrap();
        assert_eq!(EventEnvelope::decode(&encoded).unwrap(), envelope);

        let mut corrupted = encoded.clone();
        *corrupted.last_mut().unwrap() ^= 1;
        assert_eq!(
            EventEnvelope::decode(&corrupted),
            Err(ProtocolError::ChecksumMismatch)
        );

        let mut identity_corrupted = encoded;
        identity_corrupted[8] ^= 1;
        assert_eq!(
            EventEnvelope::decode(&identity_corrupted),
            Err(ProtocolError::ChecksumMismatch)
        );
    }

    #[test]
    fn bounded_history_fails_closed_when_reconnect_cursor_is_too_old() {
        let origin = NodeIdentity::new(7, 1);
        let mut journal = SemanticJournal::new(origin, 2).unwrap();
        for sequence in 1..=3 {
            journal
                .publish(SemanticEvent::Learning {
                    subject: "learner".into(),
                    event: learning_event(
                        sequence,
                        ((sequence - 1) * 100) as u16,
                        (sequence * 100) as u16,
                    ),
                })
                .unwrap();
        }
        assert_eq!(
            journal.replay_from(ReconnectCursor::fresh(origin)),
            Err(JournalError::HistoryGap {
                cursor: 1,
                oldest: 2
            })
        );
    }
}
