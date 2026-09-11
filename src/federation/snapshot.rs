use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

use super::transport::AuthenticatedPeerBinding;
use super::{
    decode_entity, decode_entity_state, decode_governance_event, decode_interaction_event,
    decode_learning_event, decode_material, decode_rule_change, encode_governance_event,
    encode_interaction_event, encode_learning_event, encode_rule_change, entity_state_tag,
    entity_tag, fnv1a32_parts, material_tag, validate_interaction_event, InboxState, NodeIdentity,
    ProtocolError, Reader, ReconnectCursor, ReplicaReceiver, ReplicaState, SemanticJournal,
    LINEAGE_SEED, MAX_LEARNERS,
};
use crate::governance::{
    FederationGovernanceSnapshot, GovernanceState, Proposal, ProposalId, ProposalStatus,
    VoteChoice, VotingRule,
};
use crate::interaction::{
    InteractionSnapshotEntry, InteractionState, SemanticEntityId, SemanticEntityState,
    MAX_INTERACTION_EVENTS, MAX_SEMANTIC_ENTITIES,
};
use crate::knowledge::{QuestId, ReviewCard, ReviewCardId, ReviewSchedule, REVIEW_CARD_LIMIT};
use crate::mastery::{
    MasteryGraph, MasteryNodeId, MasterySnapshotNode, MasteryState, MAX_MASTERY_NODES,
    SYNTH_CONTEXTUAL_TRUST, SYNTH_VERIFIABLE_PUBLICATION,
};
use crate::world::{Coord, FederationWorldSnapshot, World, WorldRules, ZonePolicy, ZoneRule};

pub const SNAPSHOT_MAGIC: [u8; 4] = *b"DGS1";
pub const SNAPSHOT_VERSION: u8 = 1;
pub const SNAPSHOT_CHUNK_MAGIC: [u8; 4] = *b"DGC1";
pub const SNAPSHOT_CHUNK_VERSION: u8 = 1;
pub const MAX_SNAPSHOT_BYTES: usize = 128 * 1024;
pub const MAX_SNAPSHOT_CHUNKS: usize = 128;
pub const SNAPSHOT_CHUNK_PAYLOAD_BYTES: usize = 1024;
pub const MAX_WORLD_CELLS: usize = 4096;
pub const MAX_ZONES: usize = 64;
pub const MAX_GOVERNANCE_VOTERS: usize = 64;
pub const MAX_GOVERNANCE_PROPOSALS: usize = 64;
pub const MAX_GOVERNANCE_EVENTS: usize = 64;
pub const MAX_SNAPSHOT_STRING_BYTES: usize = 128;
pub const MAX_LEARNING_EVENTS_PER_SUBJECT: usize = 64;
pub const LEGACY_WORLD_SCHEMA_VERSION: u16 = 2;
pub const RAW_TILE_WORLD_SCHEMA_VERSION: u16 = 3;
pub const WORLD_SCHEMA_VERSION: u16 = 4;

const SNAPSHOT_HEADER_BYTES: usize = 96;
const CHUNK_HEADER_BYTES: usize = 52;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RealmId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotRequest {
    pub realm: RealmId,
    pub origin: NodeIdentity,
    pub cursor: ReconnectCursor,
    pub lineage_hash: u64,
    pub state_fingerprint: u64,
}

fn decode_world_compact(reader: &mut Reader<'_>) -> Result<World, SnapshotError> {
    let width = reader.i32()?;
    let height = reader.i32()?;
    let revision = reader.u64()?;
    let node_id = reader.u32()?;
    let next_event_sequence = reader.u64()?;
    let rules = decode_rules(reader)?;
    let zone_count = usize::from(reader.u16()?);
    if zone_count > MAX_ZONES {
        return Err(capacity("zones", zone_count, MAX_ZONES));
    }
    let mut zones = Vec::with_capacity(zone_count);
    for _ in 0..zone_count {
        let min = decode_coord(reader)?;
        let max = decode_coord(reader)?;
        let policy = match reader.u8()? {
            0 => ZonePolicy::Public,
            1 => ZonePolicy::Protected,
            2 => ZonePolicy::Claimed {
                owner: reader.short_string("zone owner", super::MAX_ACTOR_BYTES)?,
            },
            _ => return Err(SnapshotError::Malformed("invalid zone policy tag")),
        };
        let label = reader.short_string("zone label", MAX_SNAPSHOT_STRING_BYTES)?;
        zones.push(ZoneRule {
            min,
            max,
            policy,
            label,
        });
    }
    let tile_count = reader.u32()? as usize;
    if tile_count > MAX_WORLD_CELLS {
        return Err(capacity("world tiles", tile_count, MAX_WORLD_CELLS));
    }
    let mut tiles = Vec::with_capacity(tile_count);
    let packed_len = tile_count.div_ceil(2);
    for index in 0..packed_len {
        let packed = reader.u8()?;
        tiles.push(decode_material(u16::from(packed & 0x0f))?);
        if tiles.len() < tile_count {
            tiles.push(decode_material(u16::from(packed >> 4))?);
        } else if index + 1 == packed_len && packed >> 4 != 0 {
            return Err(SnapshotError::Malformed(
                "compact tile padding nibble is nonzero",
            ));
        }
    }
    World::from_federation_snapshot(FederationWorldSnapshot {
        width,
        height,
        tiles,
        revision,
        node_id,
        next_event_sequence,
        rules,
        zones,
    })
    .map_err(SnapshotError::Malformed)
}

fn encode_world_compact(out: &mut Vec<u8>, world: &World) -> Result<(), SnapshotError> {
    let starter = World::starter();
    if world.landmarks != starter.landmarks
        || world.fixtures != starter.fixtures
        || world.hazards != starter.hazards
    {
        return Err(SnapshotError::Malformed(
            "world static schema differs from the local deterministic schema",
        ));
    }
    let snapshot = world.federation_snapshot();
    if snapshot.tiles.len() > MAX_WORLD_CELLS {
        return Err(capacity(
            "world tiles",
            snapshot.tiles.len(),
            MAX_WORLD_CELLS,
        ));
    }
    if snapshot.zones.len() > MAX_ZONES {
        return Err(capacity("zones", snapshot.zones.len(), MAX_ZONES));
    }
    out.extend_from_slice(&snapshot.width.to_le_bytes());
    out.extend_from_slice(&snapshot.height.to_le_bytes());
    out.extend_from_slice(&snapshot.revision.to_le_bytes());
    out.extend_from_slice(&snapshot.node_id.to_le_bytes());
    out.extend_from_slice(&snapshot.next_event_sequence.to_le_bytes());
    encode_rules(out, snapshot.rules)?;
    out.extend_from_slice(&(snapshot.zones.len() as u16).to_le_bytes());
    for zone in snapshot.zones {
        encode_coord(out, zone.min);
        encode_coord(out, zone.max);
        match zone.policy {
            ZonePolicy::Public => out.push(0),
            ZonePolicy::Protected => out.push(1),
            ZonePolicy::Claimed { owner } => {
                out.push(2);
                put_snapshot_string(out, "zone owner", &owner, super::MAX_ACTOR_BYTES)?;
            }
        }
        put_snapshot_string(out, "zone label", &zone.label, MAX_SNAPSHOT_STRING_BYTES)?;
    }
    out.extend_from_slice(&(snapshot.tiles.len() as u32).to_le_bytes());
    for pair in snapshot.tiles.chunks(2) {
        let low = u8::try_from(material_tag(pair[0]))
            .map_err(|_| SnapshotError::Malformed("material tag exceeds compact nibble"))?;
        if low > 0x0f {
            return Err(SnapshotError::Malformed(
                "material tag exceeds compact nibble",
            ));
        }
        let high = if pair.len() == 2 {
            let tag = u8::try_from(material_tag(pair[1]))
                .map_err(|_| SnapshotError::Malformed("material tag exceeds compact nibble"))?;
            if tag > 0x0f {
                return Err(SnapshotError::Malformed(
                    "material tag exceeds compact nibble",
                ));
            }
            tag
        } else {
            0
        };
        out.push(low | (high << 4));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotIdentity {
    pub realm: RealmId,
    pub origin: NodeIdentity,
    pub next_sequence: u64,
    pub world_revision: u64,
    pub governance_revision: u64,
    pub content_hash: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotImage {
    pub realm: RealmId,
    pub origin: NodeIdentity,
    pub base_cursor: u64,
    pub base_lineage_hash: u64,
    pub base_state_fingerprint: u64,
    pub next_sequence: u64,
    pub end_lineage_hash: u64,
    pub world_revision: u64,
    pub governance_revision: u64,
    pub state: ReplicaState,
}

impl SnapshotImage {
    fn capture(
        request: SnapshotRequest,
        journal: &SemanticJournal,
        state: &ReplicaState,
    ) -> Result<Self, SnapshotError> {
        if request.origin != journal.origin() || request.cursor.origin != journal.origin() {
            return Err(SnapshotError::WrongOrigin {
                expected: journal.origin(),
                got: request.origin,
            });
        }
        if request.cursor.next_sequence == 0
            || request.cursor.next_sequence > journal.next_sequence()
        {
            return Err(SnapshotError::CursorAhead {
                cursor: request.cursor.next_sequence,
                next: journal.next_sequence(),
            });
        }
        let expected = journal
            .lineage_at_cursor(request.cursor.next_sequence)
            .ok_or(SnapshotError::LineageUnavailable {
                cursor: request.cursor.next_sequence,
            })?;
        if expected != request.lineage_hash {
            return Err(SnapshotError::LineageMismatch {
                expected,
                got: request.lineage_hash,
            });
        }

        if state.world.federation_snapshot().node_id != request.origin.node {
            return Err(SnapshotError::WrongOrigin {
                expected: request.origin,
                got: NodeIdentity {
                    peer: request.origin.peer,
                    node: state.world.federation_snapshot().node_id,
                },
            });
        }
        // Encoding here is also the bounded-state admission check.
        let _ = encode_replica_state(state)?;
        Ok(Self {
            realm: request.realm,
            origin: request.origin,
            base_cursor: request.cursor.next_sequence,
            base_lineage_hash: request.lineage_hash,
            base_state_fingerprint: request.state_fingerprint,
            next_sequence: journal.next_sequence(),
            end_lineage_hash: journal.lineage_hash(),
            world_revision: state.world.revision(),
            governance_revision: state.governance.revision(),
            state: state.clone(),
        })
    }

    pub fn encode(&self) -> Result<Vec<u8>, SnapshotError> {
        if self.base_cursor == 0
            || self.next_sequence == 0
            || self.next_sequence < self.base_cursor
            || self.world_revision != self.state.world.revision()
            || self.governance_revision != self.state.governance.revision()
        {
            return Err(SnapshotError::Malformed(
                "snapshot identity/revision metadata is inconsistent",
            ));
        }
        if self.base_cursor == self.next_sequence && self.base_lineage_hash != self.end_lineage_hash
        {
            return Err(SnapshotError::Malformed(
                "snapshot with no transport advance changed lineage",
            ));
        }
        let payload = encode_replica_state(&self.state)?;
        let total =
            SNAPSHOT_HEADER_BYTES
                .checked_add(payload.len())
                .ok_or(SnapshotError::TooLarge {
                    size: usize::MAX,
                    limit: MAX_SNAPSHOT_BYTES,
                })?;
        if total > MAX_SNAPSHOT_BYTES {
            return Err(SnapshotError::TooLarge {
                size: total,
                limit: MAX_SNAPSHOT_BYTES,
            });
        }

        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(&SNAPSHOT_MAGIC);
        out.push(SNAPSHOT_VERSION);
        out.extend_from_slice(&[0, 0, 0]);
        out.extend_from_slice(&self.realm.0.to_le_bytes());
        out.extend_from_slice(&self.origin.peer.0.to_le_bytes());
        out.extend_from_slice(&self.origin.node.to_le_bytes());
        out.extend_from_slice(&self.base_cursor.to_le_bytes());
        out.extend_from_slice(&self.base_lineage_hash.to_le_bytes());
        out.extend_from_slice(&self.base_state_fingerprint.to_le_bytes());
        out.extend_from_slice(&self.next_sequence.to_le_bytes());
        out.extend_from_slice(&self.end_lineage_hash.to_le_bytes());
        out.extend_from_slice(&self.world_revision.to_le_bytes());
        out.extend_from_slice(&self.governance_revision.to_le_bytes());
        out.extend_from_slice(
            &u32::try_from(payload.len())
                .map_err(|_| SnapshotError::Malformed("snapshot payload length overflow"))?
                .to_le_bytes(),
        );
        let checksum = fnv1a64_parts(&out, &payload);
        out.extend_from_slice(&checksum.to_le_bytes());
        out.extend_from_slice(&payload);
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, SnapshotError> {
        if bytes.len() > MAX_SNAPSHOT_BYTES {
            return Err(SnapshotError::TooLarge {
                size: bytes.len(),
                limit: MAX_SNAPSHOT_BYTES,
            });
        }
        if bytes.len() < SNAPSHOT_HEADER_BYTES {
            return Err(SnapshotError::Truncated);
        }
        if bytes[..4] != SNAPSHOT_MAGIC {
            return Err(SnapshotError::BadMagic);
        }
        if bytes[4] != SNAPSHOT_VERSION {
            return Err(SnapshotError::UnsupportedVersion(bytes[4]));
        }
        if bytes[5..8] != [0, 0, 0] {
            return Err(SnapshotError::Malformed(
                "snapshot reserved bits are nonzero",
            ));
        }
        let realm = RealmId(read_u64(&bytes[8..16]));
        let origin = NodeIdentity::new(read_u64(&bytes[16..24]), read_u32(&bytes[24..28]));
        let base_cursor = read_u64(&bytes[28..36]);
        let base_lineage_hash = read_u64(&bytes[36..44]);
        let base_state_fingerprint = read_u64(&bytes[44..52]);
        let next_sequence = read_u64(&bytes[52..60]);
        let end_lineage_hash = read_u64(&bytes[60..68]);
        let world_revision = read_u64(&bytes[68..76]);
        let governance_revision = read_u64(&bytes[76..84]);
        let payload_len = read_u32(&bytes[84..88]) as usize;
        let checksum = read_u64(&bytes[88..96]);
        let expected = SNAPSHOT_HEADER_BYTES
            .checked_add(payload_len)
            .ok_or(SnapshotError::Malformed("snapshot payload length overflow"))?;
        if expected != bytes.len() {
            return Err(if expected > bytes.len() {
                SnapshotError::Truncated
            } else {
                SnapshotError::TrailingBytes
            });
        }
        let payload = &bytes[SNAPSHOT_HEADER_BYTES..];
        if fnv1a64_parts(&bytes[..88], payload) != checksum {
            return Err(SnapshotError::ChecksumMismatch);
        }
        if base_cursor == 0 || next_sequence == 0 || next_sequence < base_cursor {
            return Err(SnapshotError::Malformed(
                "snapshot transport cursors are invalid",
            ));
        }
        if base_cursor == next_sequence && base_lineage_hash != end_lineage_hash {
            return Err(SnapshotError::Malformed(
                "snapshot with no transport advance changed lineage",
            ));
        }
        let state = decode_replica_state(payload)?;
        if state.world.federation_snapshot().node_id != origin.node {
            return Err(SnapshotError::WrongOrigin {
                expected: origin,
                got: NodeIdentity {
                    peer: origin.peer,
                    node: state.world.federation_snapshot().node_id,
                },
            });
        }
        if state.world.revision() != world_revision
            || state.governance.revision() != governance_revision
        {
            return Err(SnapshotError::Malformed(
                "snapshot semantic revision header does not match state",
            ));
        }
        Ok(Self {
            realm,
            origin,
            base_cursor,
            base_lineage_hash,
            base_state_fingerprint,
            next_sequence,
            end_lineage_hash,
            world_revision,
            governance_revision,
            state,
        })
    }

    pub fn identity(&self) -> Result<SnapshotIdentity, SnapshotError> {
        let encoded = self.encode()?;
        Ok(SnapshotIdentity {
            realm: self.realm,
            origin: self.origin,
            next_sequence: self.next_sequence,
            world_revision: self.world_revision,
            governance_revision: self.governance_revision,
            content_hash: fnv1a64(&encoded),
        })
    }

    pub fn chunks(&self) -> Result<Vec<SnapshotChunk>, SnapshotError> {
        let bytes = self.encode()?;
        let content_hash = fnv1a64(&bytes);
        let count = bytes.len().div_ceil(SNAPSHOT_CHUNK_PAYLOAD_BYTES);
        if count == 0 || count > MAX_SNAPSHOT_CHUNKS {
            return Err(SnapshotError::ChunkCount {
                count,
                limit: MAX_SNAPSHOT_CHUNKS,
            });
        }
        let count_u16 = u16::try_from(count)
            .map_err(|_| SnapshotError::Malformed("snapshot chunk count overflow"))?;
        let total_len = u32::try_from(bytes.len())
            .map_err(|_| SnapshotError::Malformed("snapshot size overflow"))?;
        Ok(bytes
            .chunks(SNAPSHOT_CHUNK_PAYLOAD_BYTES)
            .enumerate()
            .map(|(index, payload)| SnapshotChunk {
                realm: self.realm,
                origin: self.origin,
                content_hash,
                index: u16::try_from(index).expect("bounded snapshot chunk index"),
                count: count_u16,
                total_len,
                payload: payload.to_vec(),
            })
            .collect())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotChunk {
    pub realm: RealmId,
    pub origin: NodeIdentity,
    pub content_hash: u64,
    pub index: u16,
    pub count: u16,
    pub total_len: u32,
    pub payload: Vec<u8>,
}

impl SnapshotChunk {
    pub fn encode(&self) -> Result<Vec<u8>, SnapshotError> {
        self.validate()?;
        let mut out = Vec::with_capacity(CHUNK_HEADER_BYTES + self.payload.len());
        out.extend_from_slice(&SNAPSHOT_CHUNK_MAGIC);
        out.push(SNAPSHOT_CHUNK_VERSION);
        out.extend_from_slice(&[0, 0, 0]);
        out.extend_from_slice(&self.realm.0.to_le_bytes());
        out.extend_from_slice(&self.origin.peer.0.to_le_bytes());
        out.extend_from_slice(&self.origin.node.to_le_bytes());
        out.extend_from_slice(&self.content_hash.to_le_bytes());
        out.extend_from_slice(&self.index.to_le_bytes());
        out.extend_from_slice(&self.count.to_le_bytes());
        out.extend_from_slice(&self.total_len.to_le_bytes());
        out.extend_from_slice(
            &u16::try_from(self.payload.len())
                .map_err(|_| SnapshotError::Malformed("chunk payload length overflow"))?
                .to_le_bytes(),
        );
        out.extend_from_slice(&0_u16.to_le_bytes());
        let checksum = fnv1a32_parts(&out, &self.payload);
        out.extend_from_slice(&checksum.to_le_bytes());
        out.extend_from_slice(&self.payload);
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, SnapshotError> {
        if bytes.len() < CHUNK_HEADER_BYTES {
            return Err(SnapshotError::Truncated);
        }
        if bytes[..4] != SNAPSHOT_CHUNK_MAGIC {
            return Err(SnapshotError::BadChunkMagic);
        }
        if bytes[4] != SNAPSHOT_CHUNK_VERSION {
            return Err(SnapshotError::UnsupportedChunkVersion(bytes[4]));
        }
        if bytes[5..8] != [0, 0, 0] || bytes[46..48] != [0, 0] {
            return Err(SnapshotError::Malformed("chunk reserved bits are nonzero"));
        }
        let payload_len = usize::from(read_u16(&bytes[44..46]));
        let expected = CHUNK_HEADER_BYTES
            .checked_add(payload_len)
            .ok_or(SnapshotError::Malformed("chunk length overflow"))?;
        if expected != bytes.len() {
            return Err(if expected > bytes.len() {
                SnapshotError::Truncated
            } else {
                SnapshotError::TrailingBytes
            });
        }
        let checksum = read_u32(&bytes[48..52]);
        let payload = &bytes[CHUNK_HEADER_BYTES..];
        if fnv1a32_parts(&bytes[..48], payload) != checksum {
            return Err(SnapshotError::ChecksumMismatch);
        }
        let chunk = Self {
            realm: RealmId(read_u64(&bytes[8..16])),
            origin: NodeIdentity::new(read_u64(&bytes[16..24]), read_u32(&bytes[24..28])),
            content_hash: read_u64(&bytes[28..36]),
            index: read_u16(&bytes[36..38]),
            count: read_u16(&bytes[38..40]),
            total_len: read_u32(&bytes[40..44]),
            payload: payload.to_vec(),
        };
        chunk.validate()?;
        Ok(chunk)
    }

    fn validate(&self) -> Result<(), SnapshotError> {
        let count = usize::from(self.count);
        if count == 0 || count > MAX_SNAPSHOT_CHUNKS || usize::from(self.index) >= count {
            return Err(SnapshotError::ChunkCount {
                count,
                limit: MAX_SNAPSHOT_CHUNKS,
            });
        }
        if self.payload.is_empty() || self.payload.len() > SNAPSHOT_CHUNK_PAYLOAD_BYTES {
            return Err(SnapshotError::ChunkPayload {
                size: self.payload.len(),
                limit: SNAPSHOT_CHUNK_PAYLOAD_BYTES,
            });
        }
        let total = self.total_len as usize;
        if total == 0 || total > MAX_SNAPSHOT_BYTES {
            return Err(SnapshotError::TooLarge {
                size: total,
                limit: MAX_SNAPSHOT_BYTES,
            });
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AssemblyIdentity {
    realm: RealmId,
    origin: NodeIdentity,
    content_hash: u64,
    count: u16,
    total_len: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SnapshotAssembler {
    identity: Option<AssemblyIdentity>,
    chunks: BTreeMap<u16, Vec<u8>>,
    buffered_bytes: usize,
}

impl SnapshotAssembler {
    pub fn push(&mut self, chunk: SnapshotChunk) -> Result<ChunkDisposition, SnapshotError> {
        chunk.validate()?;
        let identity = AssemblyIdentity {
            realm: chunk.realm,
            origin: chunk.origin,
            content_hash: chunk.content_hash,
            count: chunk.count,
            total_len: chunk.total_len,
        };
        if let Some(existing) = &self.identity {
            if existing != &identity {
                return Err(SnapshotError::AssemblyIdentityMismatch);
            }
        } else {
            self.identity = Some(identity);
        }
        if let Some(existing) = self.chunks.get(&chunk.index) {
            if existing == &chunk.payload {
                return Ok(ChunkDisposition::Duplicate);
            }
            return Err(SnapshotError::ConflictingDuplicateChunk(chunk.index));
        }
        let next_bytes = self.buffered_bytes.checked_add(chunk.payload.len()).ok_or(
            SnapshotError::TooLarge {
                size: usize::MAX,
                limit: MAX_SNAPSHOT_BYTES,
            },
        )?;
        if next_bytes > MAX_SNAPSHOT_BYTES {
            return Err(SnapshotError::TooLarge {
                size: next_bytes,
                limit: MAX_SNAPSHOT_BYTES,
            });
        }
        self.buffered_bytes = next_bytes;
        self.chunks.insert(chunk.index, chunk.payload);
        Ok(if self.is_complete() {
            ChunkDisposition::Complete
        } else {
            ChunkDisposition::Buffered
        })
    }

    pub fn missing_chunks(&self) -> Vec<u16> {
        let Some(identity) = &self.identity else {
            return Vec::new();
        };
        (0..identity.count)
            .filter(|index| !self.chunks.contains_key(index))
            .collect()
    }

    pub fn is_complete(&self) -> bool {
        self.identity
            .as_ref()
            .is_some_and(|identity| self.chunks.len() == usize::from(identity.count))
    }

    pub fn finish(&self) -> Result<SnapshotImage, SnapshotError> {
        let identity = self
            .identity
            .as_ref()
            .ok_or(SnapshotError::IncompleteSnapshot)?;
        if !self.is_complete() {
            return Err(SnapshotError::IncompleteSnapshot);
        }
        let mut bytes = Vec::with_capacity(identity.total_len as usize);
        for index in 0..identity.count {
            bytes.extend_from_slice(
                self.chunks
                    .get(&index)
                    .ok_or(SnapshotError::IncompleteSnapshot)?,
            );
        }
        if bytes.len() != identity.total_len as usize {
            return Err(SnapshotError::Malformed(
                "assembled snapshot length does not match chunk metadata",
            ));
        }
        if fnv1a64(&bytes) != identity.content_hash {
            return Err(SnapshotError::ContentHashMismatch);
        }
        let snapshot = SnapshotImage::decode(&bytes)?;
        if snapshot.realm != identity.realm || snapshot.origin != identity.origin {
            return Err(SnapshotError::AssemblyIdentityMismatch);
        }
        Ok(snapshot)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkDisposition {
    Buffered,
    Duplicate,
    Complete,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotReceiver {
    realm: RealmId,
    local: NodeIdentity,
    receiver: ReplicaReceiver,
    state_fingerprint: u64,
}

impl SnapshotReceiver {
    pub fn new<I>(
        realm: RealmId,
        local: NodeIdentity,
        state: ReplicaState,
        allowed_origins: I,
    ) -> Result<Self, SnapshotError>
    where
        I: IntoIterator<Item = NodeIdentity>,
    {
        let state_fingerprint = state_fingerprint(&state)?;
        Ok(Self {
            realm,
            local,
            receiver: ReplicaReceiver::new(state, allowed_origins),
            state_fingerprint,
        })
    }

    pub const fn realm(&self) -> RealmId {
        self.realm
    }

    pub const fn local_identity(&self) -> NodeIdentity {
        self.local
    }

    pub fn receiver(&self) -> &ReplicaReceiver {
        &self.receiver
    }

    pub fn receiver_mut(&mut self) -> &mut ReplicaReceiver {
        &mut self.receiver
    }

    pub fn receive(
        &mut self,
        bytes: &[u8],
    ) -> Result<super::ReceiveDisposition, super::ReceiveError> {
        let current = state_fingerprint(&self.receiver.state).map_err(|_| {
            let divergence = super::Divergence::StateOutsideTransportLineage;
            self.receiver.halted = Some(divergence.clone());
            super::ReceiveError::Divergence(divergence)
        })?;
        if current != self.state_fingerprint {
            let divergence = super::Divergence::StateOutsideTransportLineage;
            self.receiver.halted = Some(divergence.clone());
            return Err(super::ReceiveError::Divergence(divergence));
        }
        let disposition = self.receiver.receive(bytes)?;
        if matches!(disposition, super::ReceiveDisposition::Applied { .. }) {
            self.state_fingerprint = state_fingerprint(&self.receiver.state).map_err(|_| {
                let divergence = super::Divergence::StateOutsideTransportLineage;
                self.receiver.halted = Some(divergence.clone());
                super::ReceiveError::Divergence(divergence)
            })?;
        }
        Ok(disposition)
    }

    pub fn snapshot_request(&self, origin: NodeIdentity) -> Result<SnapshotRequest, SnapshotError> {
        if self.receiver.halted().is_some() {
            return Err(SnapshotError::HaltedReplica);
        }
        let current = state_fingerprint(&self.receiver.state)?;
        if current != self.state_fingerprint {
            return Err(SnapshotError::LocalStateMutation);
        }
        let cursor = self
            .receiver
            .cursor(origin)
            .map_err(|_| SnapshotError::WrongOrigin {
                expected: origin,
                got: origin,
            })?;
        let lineage_hash = self
            .receiver
            .inboxes
            .get(&origin)
            .map(|inbox| inbox.lineage_hash)
            .unwrap_or(LINEAGE_SEED);
        Ok(SnapshotRequest {
            realm: self.realm,
            origin,
            cursor,
            lineage_hash,
            state_fingerprint: current,
        })
    }

    pub fn capture_snapshot(
        &self,
        request: SnapshotRequest,
        journal: &SemanticJournal,
    ) -> Result<SnapshotImage, SnapshotError> {
        if self.receiver.halted().is_some() {
            return Err(SnapshotError::HaltedReplica);
        }
        if request.realm != self.realm {
            return Err(SnapshotError::WrongRealm {
                expected: self.realm,
                got: request.realm,
            });
        }
        if self.local != request.origin || journal.origin() != self.local {
            return Err(SnapshotError::WrongOrigin {
                expected: self.local,
                got: request.origin,
            });
        }
        let current = state_fingerprint(&self.receiver.state)?;
        if current != self.state_fingerprint {
            return Err(SnapshotError::LocalStateMutation);
        }
        SnapshotImage::capture(request, journal, &self.receiver.state)
    }

    pub fn install(
        &mut self,
        snapshot: SnapshotImage,
        binding: &AuthenticatedPeerBinding,
    ) -> Result<SnapshotInstall, SnapshotError> {
        if self.receiver.halted().is_some() {
            return Err(SnapshotError::HaltedReplica);
        }
        // `SnapshotImage` is public for deterministic tests and storage, so callers can
        // construct one without passing through `SnapshotAssembler::finish`. Re-run the
        // bounded wire/state validation here before any install-side checks or mutation.
        let snapshot = SnapshotImage::decode(&snapshot.encode()?)?;
        if binding.realm() != self.realm
            || binding.local() != self.local
            || binding.remote() != snapshot.origin
            || snapshot.realm != self.realm
        {
            return Err(SnapshotError::AuthenticationBindingMismatch);
        }
        let cursor =
            self.receiver
                .cursor(snapshot.origin)
                .map_err(|_| SnapshotError::WrongOrigin {
                    expected: binding.remote(),
                    got: snapshot.origin,
                })?;
        let current_state_fingerprint = state_fingerprint(&self.receiver.state)?;
        if current_state_fingerprint != self.state_fingerprint {
            return Err(SnapshotError::LocalStateMutation);
        }
        let current_lineage = self
            .receiver
            .inboxes
            .get(&snapshot.origin)
            .map(|inbox| inbox.lineage_hash)
            .unwrap_or(LINEAGE_SEED);
        if snapshot.base_cursor != cursor.next_sequence
            || snapshot.base_lineage_hash != current_lineage
            || snapshot.base_state_fingerprint != current_state_fingerprint
        {
            return Err(SnapshotError::SnapshotBaseMismatch {
                expected_cursor: cursor.next_sequence,
                got_cursor: snapshot.base_cursor,
            });
        }
        if snapshot.world_revision < self.receiver.state.world.revision()
            || snapshot.governance_revision < self.receiver.state.governance.revision()
        {
            return Err(SnapshotError::SemanticRewind);
        }
        if self.receiver.inboxes.iter().any(|(origin, inbox)| {
            *origin != snapshot.origin && (inbox.next_sequence != 1 || !inbox.pending.is_empty())
        }) {
            return Err(SnapshotError::MultipleActiveOrigins);
        }
        let next_fingerprint = state_fingerprint(&snapshot.state)?;

        // All validation above is side-effect free. Commit state + cursor atomically now.
        self.receiver.state = snapshot.state;
        let inbox = self
            .receiver
            .inboxes
            .entry(snapshot.origin)
            .or_insert_with(InboxState::fresh);
        inbox.next_sequence = snapshot.next_sequence;
        inbox.lineage_hash = snapshot.end_lineage_hash;
        inbox.pending.clear();
        self.state_fingerprint = next_fingerprint;
        Ok(SnapshotInstall {
            origin: snapshot.origin,
            next_sequence: snapshot.next_sequence,
            world_revision: snapshot.world_revision,
            governance_revision: snapshot.governance_revision,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotInstall {
    pub origin: NodeIdentity,
    pub next_sequence: u64,
    pub world_revision: u64,
    pub governance_revision: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    BadMagic,
    BadChunkMagic,
    UnsupportedVersion(u8),
    UnsupportedChunkVersion(u8),
    Truncated,
    TrailingBytes,
    ChecksumMismatch,
    ContentHashMismatch,
    TooLarge {
        size: usize,
        limit: usize,
    },
    ChunkCount {
        count: usize,
        limit: usize,
    },
    ChunkPayload {
        size: usize,
        limit: usize,
    },
    AssemblyIdentityMismatch,
    ConflictingDuplicateChunk(u16),
    IncompleteSnapshot,
    WrongOrigin {
        expected: NodeIdentity,
        got: NodeIdentity,
    },
    WrongRealm {
        expected: RealmId,
        got: RealmId,
    },
    CursorAhead {
        cursor: u64,
        next: u64,
    },
    LineageMismatch {
        expected: u64,
        got: u64,
    },
    LineageUnavailable {
        cursor: u64,
    },
    SnapshotBaseMismatch {
        expected_cursor: u64,
        got_cursor: u64,
    },
    LocalStateMutation,
    AuthenticationBindingMismatch,
    HaltedReplica,
    SemanticRewind,
    MultipleActiveOrigins,
    Capacity {
        field: &'static str,
        count: usize,
        limit: usize,
    },
    Malformed(&'static str),
    Protocol(ProtocolError),
}

impl From<ProtocolError> for SnapshotError {
    fn from(value: ProtocolError) -> Self {
        Self::Protocol(value)
    }
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMagic => write!(f, "invalid snapshot magic"),
            Self::BadChunkMagic => write!(f, "invalid snapshot chunk magic"),
            Self::UnsupportedVersion(version) => write!(f, "unsupported snapshot version {version}"),
            Self::UnsupportedChunkVersion(version) => write!(f, "unsupported snapshot chunk version {version}"),
            Self::Truncated => write!(f, "truncated snapshot data"),
            Self::TrailingBytes => write!(f, "snapshot data has trailing bytes"),
            Self::ChecksumMismatch => write!(f, "snapshot accidental-corruption checksum mismatch"),
            Self::ContentHashMismatch => write!(f, "assembled snapshot content hash mismatch"),
            Self::TooLarge { size, limit } => write!(f, "snapshot size {size} exceeds limit {limit}"),
            Self::ChunkCount { count, limit } => write!(f, "snapshot chunk count {count} is outside limit {limit}"),
            Self::ChunkPayload { size, limit } => write!(f, "snapshot chunk payload {size} is outside limit {limit}"),
            Self::AssemblyIdentityMismatch => write!(f, "snapshot chunks disagree on snapshot identity"),
            Self::ConflictingDuplicateChunk(index) => write!(f, "snapshot chunk {index} was duplicated with different bytes"),
            Self::IncompleteSnapshot => write!(f, "snapshot is incomplete"),
            Self::WrongOrigin { expected, got } => write!(f, "snapshot origin {got:?} does not match expected {expected:?}"),
            Self::WrongRealm { expected, got } => write!(f, "snapshot realm {got:?} does not match expected {expected:?}"),
            Self::CursorAhead { cursor, next } => write!(f, "snapshot base cursor {cursor} is ahead of sender {next}"),
            Self::LineageMismatch { expected, got } => write!(f, "snapshot lineage {got:#x} does not match expected {expected:#x}"),
            Self::LineageUnavailable { cursor } => write!(f, "snapshot base lineage at cursor {cursor} is outside the bounded checkpoint window"),
            Self::SnapshotBaseMismatch { expected_cursor, got_cursor } => write!(f, "snapshot base cursor {got_cursor} does not match receiver cursor {expected_cursor}"),
            Self::LocalStateMutation => write!(f, "receiver semantic state changed outside its accepted transport lineage"),
            Self::AuthenticationBindingMismatch => write!(f, "snapshot realm/node does not match authenticated peer binding"),
            Self::HaltedReplica => write!(f, "halted divergent replica cannot be repaired implicitly by snapshot install"),
            Self::SemanticRewind => write!(f, "snapshot would rewind world or governance revision"),
            Self::MultipleActiveOrigins => write!(f, "snapshot install is ambiguous while another origin has active replay state"),
            Self::Capacity { field, count, limit } => write!(f, "snapshot {field} count {count} exceeds limit {limit}"),
            Self::Malformed(message) => write!(f, "malformed snapshot: {message}"),
            Self::Protocol(error) => write!(f, "snapshot semantic payload error: {error}"),
        }
    }
}

impl std::error::Error for SnapshotError {}

pub fn state_fingerprint(state: &ReplicaState) -> Result<u64, SnapshotError> {
    Ok(fnv1a64(&encode_replica_state(state)?))
}

fn encode_replica_state(state: &ReplicaState) -> Result<Vec<u8>, SnapshotError> {
    validate_world_governance_authority(&state.world, &state.governance)?;
    let mut out = Vec::new();
    out.extend_from_slice(&WORLD_SCHEMA_VERSION.to_le_bytes());
    encode_world_compact(&mut out, &state.world)?;
    encode_governance(&mut out, &state.governance)?;
    encode_learning(&mut out, &state.learning)?;
    if out.len() > MAX_SNAPSHOT_BYTES - SNAPSHOT_HEADER_BYTES {
        return Err(SnapshotError::TooLarge {
            size: out.len() + SNAPSHOT_HEADER_BYTES,
            limit: MAX_SNAPSHOT_BYTES,
        });
    }
    Ok(out)
}

fn decode_replica_state(bytes: &[u8]) -> Result<ReplicaState, SnapshotError> {
    let mut reader = Reader::new(bytes);
    let schema_version = reader.u16()?;
    if !matches!(
        schema_version,
        LEGACY_WORLD_SCHEMA_VERSION | RAW_TILE_WORLD_SCHEMA_VERSION | WORLD_SCHEMA_VERSION
    ) {
        return Err(SnapshotError::Malformed(
            "unsupported world snapshot schema",
        ));
    }
    let world = if schema_version == WORLD_SCHEMA_VERSION {
        decode_world_compact(&mut reader)?
    } else {
        decode_world(&mut reader)?
    };
    let governance = if schema_version >= RAW_TILE_WORLD_SCHEMA_VERSION {
        decode_governance(&mut reader)?
    } else {
        decode_legacy_governance(&mut reader)?
    };
    validate_world_governance_authority(&world, &governance)?;
    let learning = decode_learning(&mut reader)?;
    if !reader.is_empty() {
        return Err(SnapshotError::TrailingBytes);
    }
    Ok(ReplicaState {
        world,
        governance,
        learning,
    })
}

#[cfg(test)]
fn encode_world(out: &mut Vec<u8>, world: &World) -> Result<(), SnapshotError> {
    if world.landmarks != World::starter().landmarks {
        return Err(SnapshotError::Malformed(
            "world landmark schema differs from the local deterministic schema",
        ));
    }
    let snapshot = world.federation_snapshot();
    if snapshot.tiles.len() > MAX_WORLD_CELLS {
        return Err(capacity(
            "world tiles",
            snapshot.tiles.len(),
            MAX_WORLD_CELLS,
        ));
    }
    if snapshot.zones.len() > MAX_ZONES {
        return Err(capacity("zones", snapshot.zones.len(), MAX_ZONES));
    }
    out.extend_from_slice(&snapshot.width.to_le_bytes());
    out.extend_from_slice(&snapshot.height.to_le_bytes());
    out.extend_from_slice(&snapshot.revision.to_le_bytes());
    out.extend_from_slice(&snapshot.node_id.to_le_bytes());
    out.extend_from_slice(&snapshot.next_event_sequence.to_le_bytes());
    encode_rules(out, snapshot.rules)?;
    out.extend_from_slice(&(snapshot.zones.len() as u16).to_le_bytes());
    for zone in snapshot.zones {
        encode_coord(out, zone.min);
        encode_coord(out, zone.max);
        match zone.policy {
            ZonePolicy::Public => out.push(0),
            ZonePolicy::Protected => out.push(1),
            ZonePolicy::Claimed { owner } => {
                out.push(2);
                put_snapshot_string(out, "zone owner", &owner, super::MAX_ACTOR_BYTES)?;
            }
        }
        put_snapshot_string(out, "zone label", &zone.label, MAX_SNAPSHOT_STRING_BYTES)?;
    }
    out.extend_from_slice(&(snapshot.tiles.len() as u32).to_le_bytes());
    for material in snapshot.tiles {
        out.extend_from_slice(&material_tag(material).to_le_bytes());
    }
    Ok(())
}

fn decode_world(reader: &mut Reader<'_>) -> Result<World, SnapshotError> {
    let width = reader.i32()?;
    let height = reader.i32()?;
    let revision = reader.u64()?;
    let node_id = reader.u32()?;
    let next_event_sequence = reader.u64()?;
    let rules = decode_rules(reader)?;
    let zone_count = usize::from(reader.u16()?);
    if zone_count > MAX_ZONES {
        return Err(capacity("zones", zone_count, MAX_ZONES));
    }
    let mut zones = Vec::with_capacity(zone_count);
    for _ in 0..zone_count {
        let min = decode_coord(reader)?;
        let max = decode_coord(reader)?;
        let policy = match reader.u8()? {
            0 => ZonePolicy::Public,
            1 => ZonePolicy::Protected,
            2 => ZonePolicy::Claimed {
                owner: reader.short_string("zone owner", super::MAX_ACTOR_BYTES)?,
            },
            _ => return Err(SnapshotError::Malformed("invalid zone policy tag")),
        };
        let label = reader.short_string("zone label", MAX_SNAPSHOT_STRING_BYTES)?;
        zones.push(ZoneRule {
            min,
            max,
            policy,
            label,
        });
    }
    let tile_count = reader.u32()? as usize;
    if tile_count > MAX_WORLD_CELLS {
        return Err(capacity("world tiles", tile_count, MAX_WORLD_CELLS));
    }
    let mut tiles = Vec::with_capacity(tile_count);
    for _ in 0..tile_count {
        tiles.push(decode_material(reader.u16()?)?);
    }
    World::from_federation_snapshot(FederationWorldSnapshot {
        width,
        height,
        tiles,
        revision,
        node_id,
        next_event_sequence,
        rules,
        zones,
    })
    .map_err(SnapshotError::Malformed)
}

fn encode_rules(out: &mut Vec<u8>, rules: WorldRules) -> Result<(), SnapshotError> {
    for value in [rules.max_edit_cells, rules.max_fill_cells] {
        out.extend_from_slice(
            &u32::try_from(value)
                .map_err(|_| SnapshotError::Malformed("world rule integer overflow"))?
                .to_le_bytes(),
        );
    }
    out.extend_from_slice(&rules.protected_margin.to_le_bytes());
    out.push(u8::from(rules.public_build));
    Ok(())
}

fn decode_rules(reader: &mut Reader<'_>) -> Result<WorldRules, SnapshotError> {
    Ok(WorldRules {
        max_edit_cells: reader.u32()? as usize,
        max_fill_cells: reader.u32()? as usize,
        protected_margin: reader.i32()?,
        public_build: decode_bool(reader.u8()?)?,
    })
}

fn encode_governance(out: &mut Vec<u8>, governance: &GovernanceState) -> Result<(), SnapshotError> {
    let snapshot = governance.federation_snapshot(MAX_GOVERNANCE_EVENTS);
    if snapshot.electorate.len() > MAX_GOVERNANCE_VOTERS {
        return Err(capacity(
            "governance voters",
            snapshot.electorate.len(),
            MAX_GOVERNANCE_VOTERS,
        ));
    }
    if snapshot.proposals.len() > MAX_GOVERNANCE_PROPOSALS {
        return Err(capacity(
            "governance proposals",
            snapshot.proposals.len(),
            MAX_GOVERNANCE_PROPOSALS,
        ));
    }
    out.extend_from_slice(&snapshot.history_base_revision.to_le_bytes());
    encode_rules(out, snapshot.history_base_rules)?;
    out.extend_from_slice(&snapshot.revision.to_le_bytes());
    out.extend_from_slice(&snapshot.next_proposal.to_le_bytes());
    out.extend_from_slice(&snapshot.next_event.to_le_bytes());
    out.extend_from_slice(&(snapshot.electorate.len() as u16).to_le_bytes());
    for voter in &snapshot.electorate {
        put_snapshot_string(out, "voter", voter, super::MAX_ACTOR_BYTES)?;
    }
    out.extend_from_slice(&(snapshot.proposals.len() as u16).to_le_bytes());
    for proposal in snapshot.proposals.values() {
        encode_proposal(out, proposal)?;
    }
    out.extend_from_slice(&(snapshot.events.len() as u16).to_le_bytes());
    for event in &snapshot.events {
        encode_governance_event(out, event)?;
    }
    Ok(())
}

fn decode_governance(reader: &mut Reader<'_>) -> Result<GovernanceState, SnapshotError> {
    let history_base_revision = reader.u64()?;
    let history_base_rules = decode_rules(reader)?;
    decode_governance_body(reader, history_base_revision, history_base_rules)
}

fn decode_legacy_governance(reader: &mut Reader<'_>) -> Result<GovernanceState, SnapshotError> {
    // Schema 2 did not carry a retained-history rule baseline. It is safe to
    // recover only when the audit is complete from deterministic genesis;
    // truncated legacy histories fail closed in GovernanceState validation.
    decode_governance_body(reader, 0, WorldRules::default())
}

fn decode_governance_body(
    reader: &mut Reader<'_>,
    history_base_revision: u64,
    history_base_rules: WorldRules,
) -> Result<GovernanceState, SnapshotError> {
    let revision = reader.u64()?;
    let next_proposal = reader.u64()?;
    let next_event = reader.u64()?;
    let voter_count = usize::from(reader.u16()?);
    if voter_count == 0 || voter_count > MAX_GOVERNANCE_VOTERS {
        return Err(capacity(
            "governance voters",
            voter_count,
            MAX_GOVERNANCE_VOTERS,
        ));
    }
    let mut electorate = BTreeSet::new();
    for _ in 0..voter_count {
        if !electorate.insert(reader.short_string("voter", super::MAX_ACTOR_BYTES)?) {
            return Err(SnapshotError::Malformed("duplicate governance voter"));
        }
    }
    let proposal_count = usize::from(reader.u16()?);
    if proposal_count > MAX_GOVERNANCE_PROPOSALS {
        return Err(capacity(
            "governance proposals",
            proposal_count,
            MAX_GOVERNANCE_PROPOSALS,
        ));
    }
    let mut proposals = BTreeMap::new();
    for _ in 0..proposal_count {
        let proposal = decode_proposal(reader)?;
        if proposals.insert(proposal.id, proposal).is_some() {
            return Err(SnapshotError::Malformed("duplicate governance proposal"));
        }
    }
    let event_count = usize::from(reader.u16()?);
    if event_count > MAX_GOVERNANCE_EVENTS {
        return Err(capacity(
            "governance events",
            event_count,
            MAX_GOVERNANCE_EVENTS,
        ));
    }
    let mut events = Vec::with_capacity(event_count);
    for _ in 0..event_count {
        events.push(decode_governance_event(reader)?);
    }
    GovernanceState::from_federation_snapshot(FederationGovernanceSnapshot {
        revision,
        history_base_revision,
        history_base_rules,
        next_proposal,
        next_event,
        electorate,
        proposals,
        events,
    })
    .map_err(|_| SnapshotError::Malformed("governance snapshot validation failed"))
}

fn validate_world_governance_authority(
    world: &World,
    governance: &GovernanceState,
) -> Result<(), SnapshotError> {
    let authorized = governance
        .rules_at_revision(governance.revision())
        .map_err(|_| SnapshotError::Malformed("governance rule history is incomplete"))?;
    if world.rules != authorized {
        return Err(SnapshotError::Malformed(
            "world rule deck contradicts accepted governance history",
        ));
    }
    Ok(())
}

fn encode_proposal(out: &mut Vec<u8>, proposal: &Proposal) -> Result<(), SnapshotError> {
    if proposal.eligible_voters.len() > MAX_GOVERNANCE_VOTERS
        || proposal.votes.len() > MAX_GOVERNANCE_VOTERS
    {
        return Err(capacity(
            "proposal voters",
            proposal.eligible_voters.len().max(proposal.votes.len()),
            MAX_GOVERNANCE_VOTERS,
        ));
    }
    out.extend_from_slice(&proposal.id.0.to_le_bytes());
    put_snapshot_string(
        out,
        "proposal proposer",
        &proposal.proposer,
        super::MAX_ACTOR_BYTES,
    )?;
    encode_rule_change(out, proposal.change)?;
    match proposal.voting_rule {
        VotingRule::SimpleMajority { quorum } => {
            out.push(0);
            out.extend_from_slice(&(quorum as u32).to_le_bytes());
            out.push(0);
        }
        VotingRule::SuperMajority { quorum, percent } => {
            out.push(1);
            out.extend_from_slice(&(quorum as u32).to_le_bytes());
            out.push(percent);
        }
    }
    out.extend_from_slice(&(proposal.eligible_voters.len() as u16).to_le_bytes());
    for voter in &proposal.eligible_voters {
        put_snapshot_string(out, "eligible voter", voter, super::MAX_ACTOR_BYTES)?;
    }
    out.extend_from_slice(&(proposal.votes.len() as u16).to_le_bytes());
    for (voter, choice) in &proposal.votes {
        put_snapshot_string(out, "vote voter", voter, super::MAX_ACTOR_BYTES)?;
        out.push(match choice {
            VoteChoice::Yes => 0,
            VoteChoice::No => 1,
            VoteChoice::Abstain => 2,
        });
    }
    out.push(match proposal.status {
        ProposalStatus::Open => 0,
        ProposalStatus::Accepted => 1,
        ProposalStatus::Rejected => 2,
    });
    Ok(())
}

fn decode_proposal(reader: &mut Reader<'_>) -> Result<Proposal, SnapshotError> {
    let id = ProposalId(reader.u64()?);
    let proposer = reader.short_string("proposal proposer", super::MAX_ACTOR_BYTES)?;
    let change = decode_rule_change(reader)?;
    let rule_tag = reader.u8()?;
    let quorum = reader.u32()? as usize;
    let percent = reader.u8()?;
    let voting_rule = match rule_tag {
        0 if percent == 0 => VotingRule::SimpleMajority { quorum },
        1 => VotingRule::SuperMajority { quorum, percent },
        _ => return Err(SnapshotError::Malformed("invalid voting rule tag")),
    };
    let eligible_count = usize::from(reader.u16()?);
    if eligible_count > MAX_GOVERNANCE_VOTERS {
        return Err(capacity(
            "proposal electorate",
            eligible_count,
            MAX_GOVERNANCE_VOTERS,
        ));
    }
    let mut eligible_voters = BTreeSet::new();
    for _ in 0..eligible_count {
        if !eligible_voters.insert(reader.short_string("eligible voter", super::MAX_ACTOR_BYTES)?) {
            return Err(SnapshotError::Malformed("duplicate eligible voter"));
        }
    }
    let vote_count = usize::from(reader.u16()?);
    if vote_count > MAX_GOVERNANCE_VOTERS {
        return Err(capacity(
            "proposal votes",
            vote_count,
            MAX_GOVERNANCE_VOTERS,
        ));
    }
    let mut votes = BTreeMap::new();
    for _ in 0..vote_count {
        let voter = reader.short_string("vote voter", super::MAX_ACTOR_BYTES)?;
        let choice = match reader.u8()? {
            0 => VoteChoice::Yes,
            1 => VoteChoice::No,
            2 => VoteChoice::Abstain,
            _ => return Err(SnapshotError::Malformed("invalid vote choice tag")),
        };
        if votes.insert(voter, choice).is_some() {
            return Err(SnapshotError::Malformed("duplicate vote voter"));
        }
    }
    let status = match reader.u8()? {
        0 => ProposalStatus::Open,
        1 => ProposalStatus::Accepted,
        2 => ProposalStatus::Rejected,
        _ => return Err(SnapshotError::Malformed("invalid proposal status tag")),
    };
    Ok(Proposal {
        id,
        proposer,
        change,
        voting_rule,
        eligible_voters,
        votes,
        status,
    })
}

fn encode_learning(
    out: &mut Vec<u8>,
    learning: &BTreeMap<String, super::FederatedLearningState>,
) -> Result<(), SnapshotError> {
    if learning.len() > MAX_LEARNERS {
        return Err(capacity("learners", learning.len(), MAX_LEARNERS));
    }
    out.extend_from_slice(&(learning.len() as u16).to_le_bytes());
    for (subject, state) in learning {
        validate_learner_projection(subject, state)?;
        put_snapshot_string(out, "learning subject", subject, super::MAX_SUBJECT_BYTES)?;
        out.extend_from_slice(&state.cursor.to_le_bytes());
        out.extend_from_slice(&state.mastery.to_le_bytes());
        for value in [
            state.xp,
            state.insight,
            state.cipher_parts,
            state.trust_marks,
            state.reputation,
        ] {
            out.extend_from_slice(&value.to_le_bytes());
        }
        out.extend_from_slice(&state.review_schedule.last_event_sequence().to_le_bytes());
        let cards: Vec<_> = state.review_schedule.cards().copied().collect();
        if cards.len() > REVIEW_CARD_LIMIT {
            return Err(capacity("review cards", cards.len(), REVIEW_CARD_LIMIT));
        }
        out.push(cards.len() as u8);
        for card in cards {
            encode_review_card(out, card);
        }
        if state.events.len() > MAX_LEARNING_EVENTS_PER_SUBJECT {
            return Err(capacity(
                "learning audit events",
                state.events.len(),
                MAX_LEARNING_EVENTS_PER_SUBJECT,
            ));
        }
        out.push(state.events.len() as u8);
        for event in &state.events {
            encode_learning_event(out, event);
        }

        let graph = MasteryGraph::canonical()
            .map_err(|_| SnapshotError::Malformed("canonical mastery graph validation failed"))?;
        let (mastery_cursor, nodes) = state
            .mastery_graph
            .federation_snapshot(&graph)
            .map_err(|_| SnapshotError::Malformed("mastery graph snapshot validation failed"))?;
        out.extend_from_slice(&mastery_cursor.to_le_bytes());
        if nodes.len() > MAX_MASTERY_NODES {
            return Err(capacity("mastery nodes", nodes.len(), MAX_MASTERY_NODES));
        }
        out.push(nodes.len() as u8);
        for node in nodes {
            out.extend_from_slice(&node.id.0.to_le_bytes());
            out.extend_from_slice(&node.progress.evidence_basis_points.to_le_bytes());
            out.extend_from_slice(&node.progress.review_due_event_sequence.to_le_bytes());
            out.push(u8::from(node.progress.synthesis_completed));
        }

        let (interaction_cursor, entries) = state
            .interactions
            .federation_snapshot()
            .map_err(|_| SnapshotError::Malformed("interaction snapshot validation failed"))?;
        out.extend_from_slice(&interaction_cursor.to_le_bytes());
        if entries.len() > MAX_SEMANTIC_ENTITIES {
            return Err(capacity(
                "semantic entities",
                entries.len(),
                MAX_SEMANTIC_ENTITIES,
            ));
        }
        out.push(entries.len() as u8);
        for entry in entries {
            out.push(entity_tag(entry.entity));
            out.push(entity_state_tag(entry.state));
        }

        if state.interaction_events.len() > MAX_INTERACTION_EVENTS {
            return Err(capacity(
                "interaction audit events",
                state.interaction_events.len(),
                MAX_INTERACTION_EVENTS,
            ));
        }
        out.push(state.interaction_events.len() as u8);
        for event in &state.interaction_events {
            validate_interaction_event(subject, event)?;
            encode_interaction_event(out, event)?;
        }
    }
    Ok(())
}

fn decode_learning(
    reader: &mut Reader<'_>,
) -> Result<BTreeMap<String, super::FederatedLearningState>, SnapshotError> {
    let count = usize::from(reader.u16()?);
    if count > MAX_LEARNERS {
        return Err(capacity("learners", count, MAX_LEARNERS));
    }
    let mut learning = BTreeMap::new();
    for _ in 0..count {
        let subject = reader.short_string("learning subject", super::MAX_SUBJECT_BYTES)?;
        if subject.is_empty() {
            return Err(SnapshotError::Malformed("learning subject is empty"));
        }
        let cursor = reader.u64()?;
        let mastery = reader.u16()?;
        let xp = reader.u64()?;
        let insight = reader.u64()?;
        let cipher_parts = reader.u64()?;
        let trust_marks = reader.u64()?;
        let reputation = reader.u64()?;
        let schedule_cursor = reader.u64()?;
        if mastery > 10_000 || schedule_cursor != cursor {
            return Err(SnapshotError::Malformed(
                "learning cursor/mastery is inconsistent",
            ));
        }
        let card_count = usize::from(reader.u8()?);
        if card_count > REVIEW_CARD_LIMIT {
            return Err(capacity("review cards", card_count, REVIEW_CARD_LIMIT));
        }
        let mut cards = Vec::with_capacity(card_count);
        for _ in 0..card_count {
            cards.push(decode_review_card(reader)?);
        }
        let review_schedule = ReviewSchedule::from_federation_snapshot(cards, schedule_cursor)
            .map_err(|_| SnapshotError::Malformed("review schedule snapshot validation failed"))?;
        let event_count = usize::from(reader.u8()?);
        if event_count > MAX_LEARNING_EVENTS_PER_SUBJECT {
            return Err(capacity(
                "learning audit events",
                event_count,
                MAX_LEARNING_EVENTS_PER_SUBJECT,
            ));
        }
        let mut events = VecDeque::with_capacity(event_count);
        let mut previous = None;
        for _ in 0..event_count {
            let event = decode_learning_event(reader)?;
            if previous.is_some_and(|sequence| event.event_sequence <= sequence) {
                return Err(SnapshotError::Malformed(
                    "learning audit tail is not monotonic",
                ));
            }
            previous = Some(event.event_sequence);
            events.push_back(event);
        }
        if cursor == 0 {
            if !events.is_empty() || !review_schedule.is_empty() {
                return Err(SnapshotError::Malformed(
                    "empty learning cursor has replay state",
                ));
            }
        } else if let Some(last) = events.back() {
            if last.event_sequence != cursor || last.mastery_after != mastery {
                return Err(SnapshotError::Malformed(
                    "learning audit tail does not reach cursor",
                ));
            }
        }

        let mastery_cursor = reader.u64()?;
        let node_count = usize::from(reader.u8()?);
        if node_count > MAX_MASTERY_NODES {
            return Err(capacity("mastery nodes", node_count, MAX_MASTERY_NODES));
        }
        let mut nodes = Vec::with_capacity(node_count);
        for _ in 0..node_count {
            nodes.push(MasterySnapshotNode {
                id: MasteryNodeId(reader.u16()?),
                progress: crate::mastery::MasteryNodeProgress {
                    evidence_basis_points: reader.u16()?,
                    review_due_event_sequence: reader.u64()?,
                    synthesis_completed: decode_bool(reader.u8()?)?,
                },
            });
        }
        if mastery_cursor != cursor {
            return Err(SnapshotError::Malformed(
                "mastery graph cursor differs from learning cursor",
            ));
        }
        let graph = MasteryGraph::canonical()
            .map_err(|_| SnapshotError::Malformed("canonical mastery graph validation failed"))?;
        let mastery_graph = MasteryState::from_federation_snapshot(&graph, mastery_cursor, nodes)
            .map_err(|_| {
            SnapshotError::Malformed("mastery graph snapshot validation failed")
        })?;

        let interaction_cursor = reader.u64()?;
        let entity_count = usize::from(reader.u8()?);
        if entity_count > MAX_SEMANTIC_ENTITIES {
            return Err(capacity(
                "semantic entities",
                entity_count,
                MAX_SEMANTIC_ENTITIES,
            ));
        }
        let mut entries = Vec::with_capacity(entity_count);
        for _ in 0..entity_count {
            entries.push(InteractionSnapshotEntry {
                entity: decode_entity(reader.u8()?)?,
                state: decode_entity_state(reader.u8()?)?,
            });
        }
        let interactions = InteractionState::from_federation_snapshot(interaction_cursor, entries)
            .map_err(|_| SnapshotError::Malformed("interaction snapshot validation failed"))?;

        let interaction_event_count = usize::from(reader.u8()?);
        if interaction_event_count > MAX_INTERACTION_EVENTS {
            return Err(capacity(
                "interaction audit events",
                interaction_event_count,
                MAX_INTERACTION_EVENTS,
            ));
        }
        let mut interaction_events = VecDeque::with_capacity(interaction_event_count);
        let mut previous_interaction_sequence: Option<u64> = None;
        for _ in 0..interaction_event_count {
            let event = decode_interaction_event(reader)?;
            validate_interaction_event(&subject, &event)?;
            if event.event_sequence == 0
                || event.event_sequence > interaction_cursor
                || previous_interaction_sequence
                    .is_some_and(|previous| event.event_sequence != previous.saturating_add(1))
            {
                return Err(SnapshotError::Malformed(
                    "interaction audit events are not a contiguous cursor suffix",
                ));
            }
            previous_interaction_sequence = Some(event.event_sequence);
            interaction_events.push_back(event);
        }
        if let Some(last) = interaction_events.back() {
            if last.event_sequence != interaction_cursor
                || u64::from(last.trust_marks_after) != trust_marks
            {
                return Err(SnapshotError::Malformed(
                    "interaction audit suffix disagrees with projected cursor/trust",
                ));
            }
        }

        let state = super::FederatedLearningState {
            cursor,
            mastery,
            xp,
            insight,
            cipher_parts,
            trust_marks,
            reputation,
            review_schedule,
            events,
            mastery_graph,
            interactions,
            interaction_events,
        };
        validate_learner_projection(&subject, &state)?;
        if learning.insert(subject, state).is_some() {
            return Err(SnapshotError::Malformed("duplicate learning subject"));
        }
    }
    Ok(learning)
}

fn validate_learner_projection(
    subject: &str,
    state: &super::FederatedLearningState,
) -> Result<(), SnapshotError> {
    if subject.is_empty() || subject.len() > super::MAX_SUBJECT_BYTES {
        return Err(SnapshotError::Malformed(
            "learning subject is outside bounded identity rules",
        ));
    }
    if state.mastery > 10_000 || state.review_schedule.last_event_sequence() != state.cursor {
        return Err(SnapshotError::Malformed(
            "learning scalar/review cursor is inconsistent",
        ));
    }
    if state.events.len() > MAX_LEARNING_EVENTS_PER_SUBJECT {
        return Err(capacity(
            "learning audit events",
            state.events.len(),
            MAX_LEARNING_EVENTS_PER_SUBJECT,
        ));
    }
    let mut previous_learning_sequence = None;
    for event in &state.events {
        if event.event_sequence == 0
            || event.event_sequence > state.cursor
            || previous_learning_sequence.is_some_and(|previous| event.event_sequence <= previous)
        {
            return Err(SnapshotError::Malformed(
                "learning audit tail is not monotonic within cursor",
            ));
        }
        previous_learning_sequence = Some(event.event_sequence);
    }
    if state.cursor == 0 {
        if !state.events.is_empty() || !state.review_schedule.is_empty() {
            return Err(SnapshotError::Malformed(
                "empty learning cursor has replay state",
            ));
        }
    } else if let Some(last) = state.events.back() {
        if last.event_sequence != state.cursor || last.mastery_after != state.mastery {
            return Err(SnapshotError::Malformed(
                "learning audit tail does not reach projected cursor/mastery",
            ));
        }
    }
    let graph = MasteryGraph::canonical()
        .map_err(|_| SnapshotError::Malformed("canonical mastery graph validation failed"))?;
    let (mastery_cursor, _) = state
        .mastery_graph
        .federation_snapshot(&graph)
        .map_err(|_| SnapshotError::Malformed("mastery graph snapshot validation failed"))?;
    if mastery_cursor != state.cursor {
        return Err(SnapshotError::Malformed(
            "mastery graph cursor differs from learning cursor",
        ));
    }
    let (interaction_cursor, _) = state
        .interactions
        .federation_snapshot()
        .map_err(|_| SnapshotError::Malformed("interaction snapshot validation failed"))?;
    if state.interaction_events.len() > MAX_INTERACTION_EVENTS {
        return Err(capacity(
            "interaction audit events",
            state.interaction_events.len(),
            MAX_INTERACTION_EVENTS,
        ));
    }
    let mut previous_interaction_sequence: Option<u64> = None;
    for event in &state.interaction_events {
        validate_interaction_event(subject, event)?;
        if event.event_sequence == 0
            || event.event_sequence > interaction_cursor
            || previous_interaction_sequence
                .is_some_and(|previous| event.event_sequence != previous.saturating_add(1))
        {
            return Err(SnapshotError::Malformed(
                "interaction audit events are not a contiguous cursor suffix",
            ));
        }
        previous_interaction_sequence = Some(event.event_sequence);
    }
    if let Some(last) = state.interaction_events.back() {
        if last.event_sequence != interaction_cursor
            || u64::from(last.trust_marks_after) != state.trust_marks
        {
            return Err(SnapshotError::Malformed(
                "interaction audit suffix disagrees with projected cursor/trust",
            ));
        }
    }

    let keeper = state
        .interactions
        .entity_state(SemanticEntityId::SwitchboardKeeper)
        .ok_or(SnapshotError::Malformed(
            "keeper interaction state is missing",
        ))?;
    let relay = state
        .interactions
        .entity_state(SemanticEntityId::ProvenanceRelay)
        .ok_or(SnapshotError::Malformed(
            "relay interaction state is missing",
        ))?;
    let verifiable = state
        .mastery_graph
        .node_mastered(&graph, SYNTH_VERIFIABLE_PUBLICATION);
    let contextual = state
        .mastery_graph
        .node_mastered(&graph, SYNTH_CONTEXTUAL_TRUST);
    if (keeper == SemanticEntityState::KeeperAuthorized) != verifiable
        || (matches!(
            relay,
            SemanticEntityState::RelayPrepared | SemanticEntityState::RelayAttested
        ) && !verifiable)
        || (relay == SemanticEntityState::RelayAttested) != contextual
    {
        return Err(SnapshotError::Malformed(
            "mastery synthesis and interaction states disagree",
        ));
    }

    let interaction_audit_is_complete = (interaction_cursor == 0
        && state.interaction_events.is_empty())
        || (state.interaction_events.len() as u64 == interaction_cursor
            && state
                .interaction_events
                .front()
                .is_some_and(|event| event.event_sequence == 1)
            && state
                .interaction_events
                .back()
                .is_some_and(|event| event.event_sequence == interaction_cursor));
    if state.cursor <= MAX_LEARNING_EVENTS_PER_SUBJECT as u64
        && state.events.len() as u64 == state.cursor
        && interaction_audit_is_complete
    {
        let events = state.events.iter().cloned().collect::<Vec<_>>();
        if events
            .iter()
            .enumerate()
            .any(|(index, event)| event.event_sequence != index as u64 + 1)
        {
            return Err(SnapshotError::Malformed(
                "complete learning audit is not exact-sequence ordered",
            ));
        }
        let replay_mastery =
            MasteryState::replay(&graph, MasteryState::canonical_domain_genesis, &events).map_err(
                |_| SnapshotError::Malformed("mastery replay from learning audit failed"),
            )?;
        let learning_trust = events.iter().fold(0_u64, |total, event| {
            total.saturating_add(u64::from(event.trust_marks_delta))
        });
        let replay = if state.interaction_events.is_empty() {
            None
        } else {
            let trust = u32::try_from(learning_trust).map_err(|_| {
                SnapshotError::Malformed("learning trust marks exceed interaction authority range")
            })?;
            let interaction_events = state.interaction_events.iter().cloned().collect::<Vec<_>>();
            Some(
                InteractionState::replay(
                    &graph,
                    replay_mastery.clone(),
                    trust,
                    &interaction_events,
                )
                .map_err(|_| SnapshotError::Malformed("interaction replay from audit failed"))?,
            )
        };
        match replay {
            Some(replay) => {
                if replay.mastery != state.mastery_graph
                    || replay.state != state.interactions
                    || u64::from(replay.trust_marks) != state.trust_marks
                {
                    return Err(SnapshotError::Malformed(
                        "projected mastery/entity state differs from full semantic replay",
                    ));
                }
            }
            None => {
                if replay_mastery != state.mastery_graph
                    || state.interactions != InteractionState::starter()
                    || learning_trust != state.trust_marks
                {
                    return Err(SnapshotError::Malformed(
                        "projected pre-interaction state differs from full learning replay",
                    ));
                }
            }
        }
    } else if let Some(last) = state.interaction_events.back() {
        if u64::from(last.trust_marks_after) != state.trust_marks {
            return Err(SnapshotError::Malformed(
                "retained interaction tail trust state differs from projected authority",
            ));
        }
    }
    Ok(())
}

fn encode_review_card(out: &mut Vec<u8>, card: ReviewCard) {
    out.push(quest_tag(card.id.quest));
    out.push(card.id.stage_index);
    out.push(card.repetitions);
    out.extend_from_slice(&card.interval_events.to_le_bytes());
    out.extend_from_slice(&card.due_event_sequence.to_le_bytes());
    out.push(card.last_score);
    out.push(card.last_confidence);
    out.extend_from_slice(&card.last_mastery.to_le_bytes());
}

fn decode_review_card(reader: &mut Reader<'_>) -> Result<ReviewCard, SnapshotError> {
    Ok(ReviewCard {
        id: ReviewCardId::new(decode_quest_tag(reader.u8()?)?, reader.u8()?),
        repetitions: reader.u8()?,
        interval_events: reader.u16()?,
        due_event_sequence: reader.u64()?,
        last_score: reader.u8()?,
        last_confidence: reader.u8()?,
        last_mastery: reader.u16()?,
    })
}

fn quest_tag(quest: QuestId) -> u8 {
    match quest {
        QuestId::RsaWorkshop => 0,
        QuestId::ElGamalRelay => 1,
        QuestId::PublicKeySynthesis => 2,
        QuestId::InstitutionalReasoning => 3,
    }
}

fn decode_quest_tag(tag: u8) -> Result<QuestId, SnapshotError> {
    match tag {
        0 => Ok(QuestId::RsaWorkshop),
        1 => Ok(QuestId::ElGamalRelay),
        2 => Ok(QuestId::PublicKeySynthesis),
        3 => Ok(QuestId::InstitutionalReasoning),
        _ => Err(SnapshotError::Malformed("invalid review quest tag")),
    }
}

fn encode_coord(out: &mut Vec<u8>, coord: Coord) {
    out.extend_from_slice(&coord.x.to_le_bytes());
    out.extend_from_slice(&coord.y.to_le_bytes());
}

fn decode_coord(reader: &mut Reader<'_>) -> Result<Coord, SnapshotError> {
    Ok(Coord::new(reader.i32()?, reader.i32()?))
}

fn decode_bool(value: u8) -> Result<bool, SnapshotError> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(SnapshotError::Malformed("invalid boolean tag")),
    }
}

fn put_snapshot_string(
    out: &mut Vec<u8>,
    field: &'static str,
    value: &str,
    limit: usize,
) -> Result<(), SnapshotError> {
    super::put_short_string(out, field, value, limit).map_err(SnapshotError::Protocol)
}

fn capacity(field: &'static str, count: usize, limit: usize) -> SnapshotError {
    SnapshotError::Capacity {
        field,
        count,
        limit,
    }
}

fn read_u16(bytes: &[u8]) -> u16 {
    u16::from_le_bytes(bytes.try_into().expect("fixed u16 slice"))
}

fn read_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().expect("fixed u32 slice"))
}

fn read_u64(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().expect("fixed u64 slice"))
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    fnv1a64_parts(bytes, &[])
}

fn fnv1a64_parts(first: &[u8], second: &[u8]) -> u64 {
    let mut hash = LINEAGE_SEED;
    for byte in first.iter().chain(second) {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::federation::{Divergence, SemanticEvent, MAX_ACTOR_BYTES};
    use crate::governance::{GovernanceEvent, RuleChange, Tally};
    use crate::world::EditOperation;

    fn apply_governance_event(
        governance: &mut GovernanceState,
        rules: &mut WorldRules,
        sequence: u64,
        change: RuleChange,
    ) {
        governance
            .apply_event(
                &GovernanceEvent {
                    event_sequence: sequence,
                    proposal_id: ProposalId(sequence),
                    base_revision: sequence - 1,
                    revision: sequence,
                    change,
                    accepted: true,
                    tally: Tally {
                        yes: 1,
                        no: 0,
                        abstain: 0,
                        eligible: 1,
                        quorum: 1,
                    },
                },
                rules,
            )
            .unwrap();
    }

    fn encode_legacy_governance_for_test(
        out: &mut Vec<u8>,
        governance: &GovernanceState,
    ) -> Result<(), SnapshotError> {
        let snapshot = governance.federation_snapshot(MAX_GOVERNANCE_EVENTS);
        out.extend_from_slice(&snapshot.revision.to_le_bytes());
        out.extend_from_slice(&snapshot.next_proposal.to_le_bytes());
        out.extend_from_slice(&snapshot.next_event.to_le_bytes());
        out.extend_from_slice(&(snapshot.electorate.len() as u16).to_le_bytes());
        for voter in &snapshot.electorate {
            put_snapshot_string(out, "voter", voter, MAX_ACTOR_BYTES)?;
        }
        out.extend_from_slice(&(snapshot.proposals.len() as u16).to_le_bytes());
        for proposal in snapshot.proposals.values() {
            encode_proposal(out, proposal)?;
        }
        out.extend_from_slice(&(snapshot.events.len() as u16).to_le_bytes());
        for event in &snapshot.events {
            encode_governance_event(out, event)?;
        }
        Ok(())
    }

    fn encode_legacy_replica_for_test(state: &ReplicaState) -> Result<Vec<u8>, SnapshotError> {
        let mut out = Vec::new();
        out.extend_from_slice(&LEGACY_WORLD_SCHEMA_VERSION.to_le_bytes());
        encode_world(&mut out, &state.world)?;
        encode_legacy_governance_for_test(&mut out, &state.governance)?;
        encode_learning(&mut out, &state.learning)?;
        Ok(out)
    }

    #[test]
    fn legacy_schema_two_accepts_complete_governance_history() {
        let mut world = World::starter();
        let mut governance = GovernanceState::starter();
        apply_governance_event(
            &mut governance,
            &mut world.rules,
            1,
            RuleChange::MaxEditCells(32),
        );
        let state = ReplicaState::new(world, governance);

        let bytes = encode_legacy_replica_for_test(&state).unwrap();
        let decoded = decode_replica_state(&bytes).unwrap();
        assert_eq!(decoded, state);
        assert_eq!(
            decoded.governance.rules_at_revision(0).unwrap(),
            WorldRules::default()
        );
        assert_eq!(
            decoded
                .governance
                .rules_at_revision(1)
                .unwrap()
                .max_edit_cells,
            32
        );
    }

    #[test]
    fn legacy_truncated_history_fails_closed_while_schema_three_keeps_a_rule_baseline() {
        let mut world = World::starter();
        let mut governance = GovernanceState::starter();
        for sequence in 1..=65 {
            let limit = 32 + usize::try_from(sequence).unwrap();
            apply_governance_event(
                &mut governance,
                &mut world.rules,
                sequence,
                RuleChange::MaxEditCells(limit),
            );
        }
        let state = ReplicaState::new(world, governance);

        let legacy = encode_legacy_replica_for_test(&state).unwrap();
        assert_eq!(
            decode_replica_state(&legacy),
            Err(SnapshotError::Malformed(
                "governance snapshot validation failed"
            ))
        );

        let current = encode_replica_state(&state).unwrap();
        let decoded = decode_replica_state(&current).unwrap();
        assert_eq!(decoded.governance.revision(), 65);
        assert!(matches!(
            decoded.governance.rules_at_revision(0),
            Err(
                crate::governance::GovernanceError::HistoricalRevisionUnavailable {
                    requested: 0,
                    earliest: 1,
                    current: 65,
                }
            )
        ));
        assert_eq!(
            decoded
                .governance
                .rules_at_revision(1)
                .unwrap()
                .max_edit_cells,
            33
        );
        assert_eq!(decoded.world.rules.max_edit_cells, 97);

        let mut stale_state = decoded;
        let mut candidate = stale_state.world.clone();
        let stale = candidate
            .apply_edit_authorized(
                "local-player",
                EditOperation::Set {
                    coord: Coord::new(3, 6),
                    material: crate::world::MaterialId::Brick,
                },
                &[],
                0,
            )
            .unwrap();
        let before = stale_state.clone();
        assert_eq!(
            stale_state.apply(&SemanticEvent::World(stale)),
            Err(Divergence::WorldGovernanceRevisionMismatch {
                claimed: 0,
                current: 65,
            })
        );
        assert_eq!(stale_state, before);
    }

    #[test]
    fn snapshot_rule_projection_cannot_contradict_governance_history() {
        let mut state = ReplicaState::starter();
        state.world.rules.max_edit_cells = 4;
        assert_eq!(
            encode_replica_state(&state),
            Err(SnapshotError::Malformed(
                "world rule deck contradicts accepted governance history"
            ))
        );
    }

    #[test]
    fn compact_snapshot_rejects_static_hazard_schema_drift() {
        let mut state = ReplicaState::starter();
        state.world.hazards.pop();

        assert_eq!(
            encode_replica_state(&state),
            Err(SnapshotError::Malformed(
                "world static schema differs from the local deterministic schema"
            ))
        );
    }
}
