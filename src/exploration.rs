use std::fmt;

use crate::world::{Coord, DistrictId, HazardKind, KnowledgeDomain};

pub const AMBIENT_PHASE_TICKS: u64 = 8;
pub const AMBIENT_CYCLE_TICKS: u64 = AMBIENT_PHASE_TICKS * 4;
pub const TOTAL_EXPLORATION_SITES: u8 = 9;
pub const MAX_SIGNAL_INTEGRITY: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionRole {
    Player,
    Observer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HazardOutcome {
    pub kind: HazardKind,
    pub phase: AmbientPhase,
    pub pressure: u8,
    pub integrity_before: u8,
    pub integrity_after: u8,
    pub desynced: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DistrictReward {
    pub district: DistrictId,
    pub visited_districts: u8,
    pub street_cred: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignalCacheReward {
    pub cache_index: u8,
    pub signal_shards: u32,
}

pub const SIGNAL_GATE_SHARD_COST: u32 = 2;
pub const TOTAL_SIGNAL_CACHES: u8 = 2;
pub const MAX_FIELD_NOTES: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncounterKind {
    CipherCourier,
    StackCurator,
    FrequencyGhost,
}

impl EncounterKind {
    pub const fn key(self) -> &'static str {
        match self {
            Self::CipherCourier => "cipher-courier",
            Self::StackCurator => "stack-curator",
            Self::FrequencyGhost => "frequency-ghost",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::CipherCourier => "Cipher Courier",
            Self::StackCurator => "Stack Curator",
            Self::FrequencyGhost => "Frequency Ghost",
        }
    }

    pub const fn lore(self) -> &'static str {
        match self {
            Self::CipherCourier => {
                "a runner trades a hand-indexed route fragment for one clean field note"
            }
            Self::StackCurator => {
                "a night curator cross-links shelf marginalia, disputed sources, and safe passages"
            }
            Self::FrequencyGhost => {
                "a clipped pirate-band transmission resolves into coordinates and a provenance tag"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoamingEncounter {
    pub district: DistrictId,
    pub cycle: u64,
    pub coord: Coord,
    pub glyph: char,
    pub kind: EncounterKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncounterReward {
    pub district: DistrictId,
    pub cycle: u64,
    pub field_notes: u8,
}

const ENCOUNTER_COORDS: [[Coord; 4]; 3] = [
    [
        Coord::new(17, 11),
        Coord::new(22, 11),
        Coord::new(30, 11),
        Coord::new(40, 11),
    ],
    [
        Coord::new(54, 11),
        Coord::new(62, 11),
        Coord::new(74, 11),
        Coord::new(90, 11),
    ],
    [
        Coord::new(100, 11),
        Coord::new(111, 11),
        Coord::new(124, 11),
        Coord::new(138, 11),
    ],
];

impl SessionRole {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Observer => "observer",
        }
    }

    pub const fn can_mutate(self) -> bool {
        matches!(self, Self::Player)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionIdentityError(&'static str);

impl fmt::Display for SessionIdentityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for SessionIdentityError {}

pub fn validate_session_identity(value: &str) -> Result<(), SessionIdentityError> {
    if value.is_empty() || value.len() > 32 {
        return Err(SessionIdentityError(
            "session identity must contain 1..=32 ASCII characters",
        ));
    }
    if !value
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(SessionIdentityError(
            "session identity may contain only ASCII letters, digits, '-' and '_'",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmbientPhase {
    BlueHour,
    OpenStacks,
    PrimeCypher,
    AfterHours,
}

impl AmbientPhase {
    pub const ALL: [Self; 4] = [
        Self::BlueHour,
        Self::OpenStacks,
        Self::PrimeCypher,
        Self::AfterHours,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::BlueHour => "blue-hour",
            Self::OpenStacks => "open-stacks",
            Self::PrimeCypher => "prime-cypher",
            Self::AfterHours => "after-hours",
        }
    }

    pub const fn tag(self) -> u8 {
        match self {
            Self::BlueHour => 0,
            Self::OpenStacks => 1,
            Self::PrimeCypher => 2,
            Self::AfterHours => 3,
        }
    }

    pub const fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            0 => Some(Self::BlueHour),
            1 => Some(Self::OpenStacks),
            2 => Some(Self::PrimeCypher),
            3 => Some(Self::AfterHours),
            _ => None,
        }
    }

    pub const fn atmosphere(self) -> &'static str {
        match self {
            Self::BlueHour => "cold neon comes up across the yard; archive shutters are still low",
            Self::OpenStacks => "archive booths open and the grid fills with readers and builders",
            Self::PrimeCypher => {
                "the Breakbeat Commons circle is live; one session reward is available this cycle"
            }
            Self::AfterHours => {
                "ink walls go dark, relay lamps stay on, and the yard becomes quiet study space"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseAdvance {
    pub before: AmbientPhase,
    pub after: AmbientPhase,
}

impl PhaseAdvance {
    pub const fn changed(self) -> bool {
        self.before as u8 != self.after as u8
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiscoveryReward {
    pub discovered_sites: u8,
    pub street_cred: u32,
    pub milestone: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CypherReward {
    pub cypher_tokens: u32,
    pub street_cred: u32,
    pub cycle: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplorationState {
    tick: u64,
    discovered_mask: u16,
    last_cypher_cycle: Option<u64>,
    street_cred: u32,
    cypher_tokens: u32,
    district_mask: u8,
    signal_cache_mask: u8,
    signal_shards: u32,
    signal_gate_unlocked: bool,
    signal_integrity: u8,
    hazard_contacts: u32,
    desyncs: u32,
    field_notes: u8,
    encounter_claim_cycles: [Option<u64>; 3],
}

impl Default for ExplorationState {
    fn default() -> Self {
        Self::new()
    }
}

impl ExplorationState {
    pub const fn new() -> Self {
        Self {
            tick: 0,
            discovered_mask: 0,
            last_cypher_cycle: None,
            street_cred: 0,
            cypher_tokens: 0,
            district_mask: 1 << DistrictId::CypherYard as u8,
            signal_cache_mask: 0,
            signal_shards: 0,
            signal_gate_unlocked: false,
            signal_integrity: MAX_SIGNAL_INTEGRITY,
            hazard_contacts: 0,
            desyncs: 0,
            field_notes: 0,
            encounter_claim_cycles: [None; 3],
        }
    }

    pub const fn tick(&self) -> u64 {
        self.tick
    }

    pub const fn cycle(&self) -> u64 {
        self.tick / AMBIENT_CYCLE_TICKS
    }

    pub const fn phase(&self) -> AmbientPhase {
        phase_at(self.tick)
    }

    pub fn advance(&mut self) -> PhaseAdvance {
        let before = self.phase();
        self.tick = self.tick.saturating_add(1);
        PhaseAdvance {
            before,
            after: self.phase(),
        }
    }

    pub fn discovered(&self, domain: KnowledgeDomain) -> bool {
        self.discovered_mask & domain_bit(domain) != 0
    }

    pub fn discovered_sites(&self) -> u8 {
        u8::try_from(self.discovered_mask.count_ones()).unwrap_or(TOTAL_EXPLORATION_SITES)
    }

    pub const fn street_cred(&self) -> u32 {
        self.street_cred
    }

    pub const fn cypher_tokens(&self) -> u32 {
        self.cypher_tokens
    }

    pub const fn signal_shards(&self) -> u32 {
        self.signal_shards
    }

    pub const fn signal_gate_unlocked(&self) -> bool {
        self.signal_gate_unlocked
    }

    pub const fn signal_integrity(&self) -> u8 {
        self.signal_integrity
    }

    pub const fn hazard_contacts(&self) -> u32 {
        self.hazard_contacts
    }

    pub const fn desyncs(&self) -> u32 {
        self.desyncs
    }

    pub const fn field_notes(&self) -> u8 {
        self.field_notes
    }

    pub fn encounter_claimed(&self, district: DistrictId) -> bool {
        self.encounter_claim_cycles[district as usize] == Some(self.cycle())
    }

    pub fn claim_roaming_encounter(
        &mut self,
        district: DistrictId,
    ) -> Result<EncounterReward, &'static str> {
        let cycle = self.cycle();
        if self.encounter_claim_cycles[district as usize] == Some(cycle) {
            return Err("this district encounter is already logged for the current pulse cycle");
        }
        if self.field_notes >= MAX_FIELD_NOTES {
            return Err(
                "field-note folio is full; spend a note at the Afterimage Terminal before claiming another",
            );
        }
        self.encounter_claim_cycles[district as usize] = Some(cycle);
        self.field_notes = self.field_notes.saturating_add(1).min(MAX_FIELD_NOTES);
        Ok(EncounterReward {
            district,
            cycle,
            field_notes: 1,
        })
    }

    pub fn spend_field_note_grounding(&mut self) -> Result<u8, &'static str> {
        if self.field_notes == 0 {
            return Err("no field-notes are available for grounding");
        }
        if self.signal_integrity >= MAX_SIGNAL_INTEGRITY {
            return Err("signal integrity is already fully grounded");
        }
        self.field_notes -= 1;
        Ok(self.recharge_signal_integrity(2))
    }

    pub fn recharge_signal_integrity(&mut self, amount: u8) -> u8 {
        let before = self.signal_integrity;
        self.signal_integrity = self
            .signal_integrity
            .saturating_add(amount)
            .min(MAX_SIGNAL_INTEGRITY);
        self.signal_integrity - before
    }

    pub fn restore_signal_integrity(&mut self) -> u8 {
        self.recharge_signal_integrity(MAX_SIGNAL_INTEGRITY)
    }

    pub fn apply_hazard(&mut self, kind: HazardKind) -> HazardOutcome {
        let phase = self.phase();
        let pressure = hazard_pressure(kind, phase);
        let integrity_before = self.signal_integrity;
        if pressure == 0 {
            return HazardOutcome {
                kind,
                phase,
                pressure,
                integrity_before,
                integrity_after: integrity_before,
                desynced: false,
            };
        }

        self.hazard_contacts = self.hazard_contacts.saturating_add(1);
        let desynced = pressure >= self.signal_integrity;
        if desynced {
            self.desyncs = self.desyncs.saturating_add(1);
            self.signal_integrity = MAX_SIGNAL_INTEGRITY;
        } else {
            self.signal_integrity -= pressure;
        }
        HazardOutcome {
            kind,
            phase,
            pressure,
            integrity_before,
            integrity_after: self.signal_integrity,
            desynced,
        }
    }

    pub fn visited_district(&self, district: DistrictId) -> bool {
        self.district_mask & district_bit(district) != 0
    }

    pub fn visited_districts(&self) -> u8 {
        u8::try_from(self.district_mask.count_ones()).unwrap_or(DistrictId::ALL.len() as u8)
    }

    pub fn enter_district(&mut self, district: DistrictId) -> Option<DistrictReward> {
        let bit = district_bit(district);
        if self.district_mask & bit != 0 {
            return None;
        }
        self.district_mask |= bit;
        let street_cred = match district {
            DistrictId::CypherYard => 0,
            DistrictId::ArchiveAnnex => 1,
            DistrictId::SignalVault => 2,
        };
        self.street_cred = self.street_cred.saturating_add(street_cred);
        Some(DistrictReward {
            district,
            visited_districts: self.visited_districts(),
            street_cred,
        })
    }

    pub fn claim_signal_cache(&mut self, cache_index: u8) -> Option<SignalCacheReward> {
        if cache_index >= TOTAL_SIGNAL_CACHES {
            return None;
        }
        let bit = 1_u8 << cache_index;
        if self.signal_cache_mask & bit != 0 {
            return None;
        }
        self.signal_cache_mask |= bit;
        self.signal_shards = self.signal_shards.saturating_add(1);
        Some(SignalCacheReward {
            cache_index,
            signal_shards: 1,
        })
    }

    pub fn claimed_signal_caches(&self) -> u8 {
        u8::try_from(self.signal_cache_mask.count_ones()).unwrap_or(TOTAL_SIGNAL_CACHES)
    }

    pub fn unlock_signal_gate(&mut self) -> Result<u32, &'static str> {
        if self.signal_gate_unlocked {
            return Err("Signal Vault gate is already unlocked");
        }
        if self.signal_shards < SIGNAL_GATE_SHARD_COST {
            return Err("Signal Vault gate needs two signal-shards from Archive Annex caches");
        }
        self.signal_shards -= SIGNAL_GATE_SHARD_COST;
        self.signal_gate_unlocked = true;
        Ok(SIGNAL_GATE_SHARD_COST)
    }

    pub fn discover(&mut self, domain: KnowledgeDomain) -> Option<DiscoveryReward> {
        let bit = domain_bit(domain);
        if self.discovered_mask & bit != 0 {
            return None;
        }
        self.discovered_mask |= bit;
        let discovered_sites = self.discovered_sites();
        let (milestone, street_cred) = match discovered_sites {
            3 => (Some(3), 2),
            6 => (Some(6), 4),
            9 => (Some(9), 8),
            _ => (None, 0),
        };
        self.street_cred = self.street_cred.saturating_add(street_cred);
        Some(DiscoveryReward {
            discovered_sites,
            street_cred,
            milestone,
        })
    }

    pub fn claim_cypher_session(&mut self) -> Result<CypherReward, &'static str> {
        if self.phase() != AmbientPhase::PrimeCypher {
            return Err("the Commons circle opens only during prime-cypher");
        }
        let cycle = self.cycle();
        if self.last_cypher_cycle == Some(cycle) {
            return Err("this cycle's Commons session reward is already claimed");
        }
        self.last_cypher_cycle = Some(cycle);
        self.cypher_tokens = self.cypher_tokens.saturating_add(1);
        self.street_cred = self.street_cred.saturating_add(1);
        Ok(CypherReward {
            cypher_tokens: 1,
            street_cred: 1,
            cycle,
        })
    }

    pub fn ticks_until_prime_cypher(&self) -> u64 {
        let position = self.tick % AMBIENT_CYCLE_TICKS;
        let prime_start = AMBIENT_PHASE_TICKS * 2;
        if (prime_start..prime_start + AMBIENT_PHASE_TICKS).contains(&position) {
            0
        } else if position < prime_start {
            prime_start - position
        } else {
            AMBIENT_CYCLE_TICKS - position + prime_start
        }
    }

    pub fn objective_summary(&self) -> String {
        let count = self.discovered_sites();
        let next = if count < 3 {
            3
        } else if count < 6 {
            6
        } else if count < TOTAL_EXPLORATION_SITES {
            TOTAL_EXPLORATION_SITES
        } else {
            0
        };
        let district_route = if !self.visited_district(DistrictId::ArchiveAnnex) {
            "DISTRICT ROUTE: cross the east gate into Archive Annex"
        } else if !self.signal_gate_unlocked {
            if self.signal_shards < SIGNAL_GATE_SHARD_COST {
                "DISTRICT ROUTE: locate both ! signal caches in Archive Annex and visit them"
            } else {
                "DISTRICT ROUTE: return to = Signal Vault gate and visit to unlock it"
            }
        } else if !self.visited_district(DistrictId::SignalVault) {
            "DISTRICT ROUTE: Signal Vault access live; cross the east gate"
        } else {
            "DISTRICT ROUTE: 3/3 districts visited // COMPLETE"
        };
        let archive = if next == 0 {
            format!(
                "ARCHIVE CIRCUIT: {count}/{TOTAL_EXPLORATION_SITES} sites // COMPLETE // revisit Breakbeat Commons during prime-cypher for recurring sessions"
            )
        } else {
            format!(
                "ARCHIVE CIRCUIT: {count}/{TOTAL_EXPLORATION_SITES} sites // next milestone={next} // first visits log fragments; milestones award local street-cred"
            )
        };
        format!(
            "{archive} | {district_route} // caches={}/{} shards={} gate={} integrity={}/{} desyncs={} field-notes={}/{}",
            self.claimed_signal_caches(),
            TOTAL_SIGNAL_CACHES,
            self.signal_shards,
            if self.signal_gate_unlocked {
                "open"
            } else {
                "locked"
            },
            self.signal_integrity,
            MAX_SIGNAL_INTEGRITY,
            self.desyncs,
            self.field_notes,
            MAX_FIELD_NOTES,
        )
    }
}

pub fn roaming_encounter(district: DistrictId, cycle: u64) -> RoamingEncounter {
    let seed = encounter_seed(district, cycle);
    let coord = ENCOUNTER_COORDS[district as usize][(seed as usize) % 4];
    let kind = match (seed.rotate_right(11) % 3) as u8 {
        0 => EncounterKind::CipherCourier,
        1 => EncounterKind::StackCurator,
        _ => EncounterKind::FrequencyGhost,
    };
    RoamingEncounter {
        district,
        cycle,
        coord,
        glyph: '&',
        kind,
    }
}

fn encounter_seed(district: DistrictId, cycle: u64) -> u64 {
    let mut value = cycle.wrapping_add(
        0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(u64::from(district as u8).saturating_add(1)),
    );
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

pub const fn hazard_pressure(kind: HazardKind, phase: AmbientPhase) -> u8 {
    match (kind, phase) {
        (HazardKind::ArchiveStatic, AmbientPhase::BlueHour | AmbientPhase::AfterHours) => 2,
        (HazardKind::SignalFeedback, AmbientPhase::PrimeCypher | AmbientPhase::AfterHours) => 2,
        _ => 0,
    }
}

pub const fn phase_at(tick: u64) -> AmbientPhase {
    match (tick % AMBIENT_CYCLE_TICKS) / AMBIENT_PHASE_TICKS {
        0 => AmbientPhase::BlueHour,
        1 => AmbientPhase::OpenStacks,
        2 => AmbientPhase::PrimeCypher,
        _ => AmbientPhase::AfterHours,
    }
}

const fn domain_bit(domain: KnowledgeDomain) -> u16 {
    1_u16 << domain as u16
}

const fn district_bit(district: DistrictId) -> u8 {
    1_u8 << district as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambient_cycle_is_bounded_and_deterministic() {
        assert_eq!(phase_at(0), AmbientPhase::BlueHour);
        assert_eq!(phase_at(7), AmbientPhase::BlueHour);
        assert_eq!(phase_at(8), AmbientPhase::OpenStacks);
        assert_eq!(phase_at(16), AmbientPhase::PrimeCypher);
        assert_eq!(phase_at(24), AmbientPhase::AfterHours);
        assert_eq!(phase_at(32), AmbientPhase::BlueHour);
    }

    #[test]
    fn discovery_rewards_only_first_visits_and_marks_milestones() {
        let mut state = ExplorationState::new();
        assert_eq!(
            state.discover(KnowledgeDomain::Coding).unwrap().street_cred,
            0
        );
        assert!(state.discover(KnowledgeDomain::Coding).is_none());
        state.discover(KnowledgeDomain::UrbanArt).unwrap();
        let third = state.discover(KnowledgeDomain::Drawing).unwrap();
        assert_eq!(third.milestone, Some(3));
        assert_eq!(third.street_cred, 2);
        assert_eq!(state.street_cred(), 2);
    }

    #[test]
    fn cypher_reward_is_phase_and_cycle_gated() {
        let mut state = ExplorationState::new();
        assert!(state.claim_cypher_session().is_err());
        for _ in 0..16 {
            state.advance();
        }
        assert_eq!(state.phase(), AmbientPhase::PrimeCypher);
        assert_eq!(state.claim_cypher_session().unwrap().cycle, 0);
        assert_eq!(state.cypher_tokens(), 1);
        assert!(state.claim_cypher_session().is_err());
        for _ in 0..32 {
            state.advance();
        }
        assert_eq!(state.claim_cypher_session().unwrap().cycle, 1);
    }

    #[test]
    fn identity_validation_is_small_and_fail_closed() {
        for valid in ["local-player", "flo_01", "A9"] {
            assert!(validate_session_identity(valid).is_ok());
        }
        for invalid in ["", "has space", "../../peer", "unicode-ä"] {
            assert!(validate_session_identity(invalid).is_err());
        }
    }

    #[test]
    fn hazard_pressure_follows_the_ambient_clock_and_desync_resets_integrity() {
        assert_eq!(
            hazard_pressure(HazardKind::ArchiveStatic, AmbientPhase::BlueHour),
            2
        );
        assert_eq!(
            hazard_pressure(HazardKind::ArchiveStatic, AmbientPhase::PrimeCypher),
            0
        );
        assert_eq!(
            hazard_pressure(HazardKind::SignalFeedback, AmbientPhase::OpenStacks),
            0
        );
        assert_eq!(
            hazard_pressure(HazardKind::SignalFeedback, AmbientPhase::AfterHours),
            2
        );

        let mut state = ExplorationState::new();
        let first = state.apply_hazard(HazardKind::ArchiveStatic);
        assert_eq!((first.integrity_before, first.integrity_after), (6, 4));
        state.apply_hazard(HazardKind::ArchiveStatic);
        let desync = state.apply_hazard(HazardKind::ArchiveStatic);
        assert!(desync.desynced);
        assert_eq!(state.signal_integrity(), MAX_SIGNAL_INTEGRITY);
        assert_eq!(state.hazard_contacts(), 3);
        assert_eq!(state.desyncs(), 1);
    }
}
