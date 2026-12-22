use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const WORLD_WIDTH: i16 = 32;
pub const WORLD_HEIGHT: i16 = 15;
pub const MAX_CHAT_BYTES: usize = 240;
pub const MAX_PLAYERS: usize = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Position {
    pub x: i16,
    pub y: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tile {
    Wall,
    Floor,
    Water,
    GateClosed,
    GateOpen,
}

impl Tile {
    pub fn glyph(self) -> char {
        match self {
            Self::Wall => '#',
            Self::Floor => '.',
            Self::Water => '~',
            Self::GateClosed => '+',
            Self::GateOpen => '/',
        }
    }

    pub fn walkable(self) -> bool {
        matches!(self, Self::Floor | Self::GateOpen)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum KnowledgeDomain {
    Existentialism,
    ComputerScience,
    UrbanArt,
    DrawingComposition,
    NinetiesRap,
    Blaxploitation,
    Hardboiled,
    ClassicScienceFiction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum District {
    Commons,
    SisypheanSteps,
    CompilerYard,
    WallOfNames,
    ArchiveLine,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mastery {
    pub score_permille: u16,
    pub attempts: u16,
    pub due_epoch: u64,
    pub confidence_bias: i16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerState {
    pub id: String,
    pub position: Position,
    pub xp: u32,
    pub resources: u32,
    pub reputation: BTreeMap<String, i32>,
    pub mastery: BTreeMap<KnowledgeDomain, Mastery>,
    pub inventory: BTreeSet<String>,
    pub completed_quests: BTreeSet<String>,
    pub connected: bool,
    pub last_cursor: u64,
}

impl PlayerState {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            position: Position { x: 15, y: 7 },
            xp: 0,
            resources: 0,
            reputation: BTreeMap::new(),
            mastery: BTreeMap::new(),
            inventory: BTreeSet::new(),
            completed_quests: BTreeSet::new(),
            connected: true,
            last_cursor: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Npc {
    pub id: String,
    pub name: String,
    pub position: Position,
    pub district: District,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldObject {
    pub id: String,
    pub glyph: char,
    pub position: Position,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub cursor: u64,
    pub from: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoopPuzzle {
    pub id: String,
    pub contributions: BTreeMap<String, String>,
    pub solved: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum GovernableKey {
    PublicGateOpen,
    ResourceRate,
    ArchiveLampPeriod,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GovernableValue {
    Bool(bool),
    U32(u32),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GovernableState {
    pub public_gate_open: bool,
    pub resource_rate: u32,
    pub archive_lamp_period: u32,
}

impl Default for GovernableState {
    fn default() -> Self {
        Self {
            public_gate_open: false,
            resource_rate: 1,
            archive_lamp_period: 8,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SafetyInvariants {
    pub max_payload_bytes: usize,
    pub max_world_width: i16,
    pub max_world_height: i16,
    pub max_federation_hops: u8,
}

impl Default for SafetyInvariants {
    fn default() -> Self {
        Self {
            max_payload_bytes: 16 * 1024,
            max_world_width: 64,
            max_world_height: 32,
            max_federation_hops: 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Capability {
    Content,
    Presence,
    Governance,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerTrust {
    pub node_id: String,
    pub capabilities: BTreeSet<Capability>,
    pub revoked: bool,
    pub governance_opt_in: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionScope {
    RealmLocal,
    Federated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VotingMechanism {
    SimpleMajority,
    QualifiedMajority { threshold_permille: u16 },
    Approval,
    RankedChoice,
    CondorcetCopeland,
    Quadratic,
    LiquidDelegated,
    Consensus { threshold_permille: u16 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BallotChoice {
    Yes,
    No,
    Abstain,
    Delegate(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProposalStatus {
    Open,
    Rejected,
    Scheduled,
    Active,
    RolledBack,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    pub id: u64,
    pub origin_realm: String,
    pub proposer: String,
    pub scope: DecisionScope,
    pub mechanism: VotingMechanism,
    pub key: GovernableKey,
    pub value: GovernableValue,
    pub previous_value: GovernableValue,
    pub eligible: BTreeSet<String>,
    pub ballots: BTreeMap<String, BallotChoice>,
    pub quorum_permille: u16,
    pub created_epoch: u64,
    pub vote_end_epoch: u64,
    pub activation_epoch: Option<u64>,
    pub sunset_epoch: Option<u64>,
    pub status: ProposalStatus,
    pub outcome_proof: Option<String>,
    pub imported_intent_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestDefinition {
    pub id: String,
    pub title: String,
    pub district: District,
    pub domains: Vec<KnowledgeDomain>,
    pub prompt: String,
    pub rubric_terms: Vec<String>,
    pub min_terms_for_pass: usize,
    pub base_xp: u32,
    pub base_resources: u32,
    pub unlock: Option<String>,
    pub synthesis_note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestResult {
    pub quest_id: String,
    pub score_permille: u16,
    pub confidence: u8,
    pub xp_awarded: u32,
    pub resources_awarded: u32,
    pub mastery_delta: i16,
    pub unlocked: Option<String>,
    pub feedback: String,
    pub next_review_epoch: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub realm_id: String,
    pub epoch: u64,
    pub cursor: u64,
    pub rows: Vec<String>,
    pub players: BTreeMap<String, PlayerState>,
    pub npcs: Vec<Npc>,
    pub objects: Vec<WorldObject>,
    pub governable: GovernableState,
    pub recent_chat: Vec<ChatMessage>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldDelta {
    PlayerJoined(PlayerState),
    PlayerMoved {
        id: String,
        from: Position,
        to: Position,
    },
    Progression {
        id: String,
        xp: u32,
        resources: u32,
        item: Option<String>,
    },
    Chat(ChatMessage),
    PuzzleSolved {
        id: String,
        players: Vec<String>,
    },
    GovernableChanged {
        key: GovernableKey,
        value: GovernableValue,
    },
    FederationImported {
        event_id: String,
        origin: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeltaRecord {
    pub cursor: u64,
    pub delta: WorldDelta,
}

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
