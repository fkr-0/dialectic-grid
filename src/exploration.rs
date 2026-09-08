use std::fmt;

use crate::world::KnowledgeDomain;

pub const AMBIENT_PHASE_TICKS: u64 = 8;
pub const AMBIENT_CYCLE_TICKS: u64 = AMBIENT_PHASE_TICKS * 4;
pub const TOTAL_EXPLORATION_SITES: u8 = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionRole {
    Player,
    Observer,
}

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
        if next == 0 {
            format!(
                "ARCHIVE CIRCUIT: {count}/{TOTAL_EXPLORATION_SITES} sites // COMPLETE // revisit Breakbeat Commons during prime-cypher for recurring sessions"
            )
        } else {
            format!(
                "ARCHIVE CIRCUIT: {count}/{TOTAL_EXPLORATION_SITES} sites // next milestone={next} // first visits log fragments; milestones award local street-cred"
            )
        }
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
}
