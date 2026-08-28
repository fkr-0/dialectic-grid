use std::collections::BTreeMap;
use std::fmt;

use crate::world::KnowledgeDomain;

pub const QUEST_STAGE_COUNT: usize = 4;
pub const PASSING_SCORE: u8 = 60;
pub const REVIEW_CARD_LIMIT: usize = 16;
pub const MAX_REVIEW_INTERVAL_EVENTS: u16 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KnowledgeTopic {
    PublicKeyCryptography,
    Rsa,
    ElGamal,
    InstitutionalReasoning,
}

impl KnowledgeTopic {
    pub const ALL: [Self; 4] = [
        Self::PublicKeyCryptography,
        Self::Rsa,
        Self::ElGamal,
        Self::InstitutionalReasoning,
    ];

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "pubkey" | "public-key" | "public-key-crypto" | "pkc" | "crypto" => {
                Some(Self::PublicKeyCryptography)
            }
            "rsa" => Some(Self::Rsa),
            "elgamal" | "el-gamal" => Some(Self::ElGamal),
            "institution" | "institutional" | "institutional-reasoning" | "authority" => {
                Some(Self::InstitutionalReasoning)
            }
            _ => None,
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::PublicKeyCryptography => "public-key-crypto",
            Self::Rsa => "rsa",
            Self::ElGamal => "elgamal",
            Self::InstitutionalReasoning => "institutional-reasoning",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::PublicKeyCryptography => "public-key cryptography",
            Self::Rsa => "RSA",
            Self::ElGamal => "ElGamal",
            Self::InstitutionalReasoning => "institutional reasoning",
        }
    }

    pub const fn domain(self) -> KnowledgeDomain {
        match self {
            Self::InstitutionalReasoning => KnowledgeDomain::Absurdism,
            _ => KnowledgeDomain::PublicKeyCrypto,
        }
    }

    pub const fn learning_focus(self) -> &'static str {
        match self {
            Self::PublicKeyCryptography => {
                "asymmetric key roles, signatures, fingerprints, trust, authenticated key exchange, forward secrecy, hybrid encryption, and threat models"
            }
            Self::Rsa => {
                "modular arithmetic, primes, inverses, exponentiation, key-generation concepts, padding, encryption/signature roles, and textbook-RSA failure modes"
            }
            Self::ElGamal => {
                "groups, discrete-log concepts, ephemeral randomness, probabilistic encryption, nonce-reuse hazards, and authenticated exchange distinctions"
            }
            Self::InstitutionalReasoning => {
                "authenticated provenance versus legitimate entitlement, materially meaningful consent, bounded emergency authority, and situated responsibility under constraint"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum QuestId {
    RsaWorkshop,
    ElGamalRelay,
    PublicKeySynthesis,
    InstitutionalReasoning,
}

impl QuestId {
    pub const ALL: [Self; 4] = [
        Self::RsaWorkshop,
        Self::ElGamalRelay,
        Self::PublicKeySynthesis,
        Self::InstitutionalReasoning,
    ];

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "rsa" | "rsa-workshop" => Some(Self::RsaWorkshop),
            "elgamal" | "el-gamal" | "elgamal-relay" => Some(Self::ElGamalRelay),
            "synthesis" | "pubkey" | "pkc" | "public-key" => Some(Self::PublicKeySynthesis),
            "institution" | "institutional" | "institutional-reasoning" | "authority" => {
                Some(Self::InstitutionalReasoning)
            }
            _ => None,
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::RsaWorkshop => "rsa",
            Self::ElGamalRelay => "elgamal",
            Self::PublicKeySynthesis => "synthesis",
            Self::InstitutionalReasoning => "institutional",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::RsaWorkshop => "RSA Printshop",
            Self::ElGamalRelay => "ElGamal Rooftop Relay",
            Self::PublicKeySynthesis => "Public-Key Synthesis Bench",
            Self::InstitutionalReasoning => "Institutional Reasoning Circuit",
        }
    }

    pub const fn topic(self) -> KnowledgeTopic {
        match self {
            Self::RsaWorkshop => KnowledgeTopic::Rsa,
            Self::ElGamalRelay => KnowledgeTopic::ElGamal,
            Self::PublicKeySynthesis => KnowledgeTopic::PublicKeyCryptography,
            Self::InstitutionalReasoning => KnowledgeTopic::InstitutionalReasoning,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScoringRule {
    Integers(&'static [u64]),
    Keywords(&'static [&'static str]),
    ConceptGroups(&'static [&'static [&'static str]]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuestStage {
    pub quest: QuestId,
    pub index: u8,
    pub title: &'static str,
    pub prompt: &'static str,
    pub synthesis: &'static str,
    scoring: ScoringRule,
}

impl QuestStage {
    pub fn score(self, answer: &str) -> u8 {
        match self.scoring {
            ScoringRule::Integers(expected) => {
                let supplied = unsigned_integers(answer);
                let matches = expected
                    .iter()
                    .enumerate()
                    .filter(|(index, expected)| supplied.get(*index) == Some(expected))
                    .count();
                fraction_score(matches, expected.len())
            }
            ScoringRule::Keywords(expected) => {
                let normalized = answer.to_ascii_lowercase();
                let matches = expected
                    .iter()
                    .filter(|keyword| normalized.contains(**keyword))
                    .count();
                fraction_score(matches, expected.len())
            }
            ScoringRule::ConceptGroups(expected) => {
                let normalized = answer.to_ascii_lowercase();
                let matches = expected
                    .iter()
                    .filter(|alternatives| {
                        alternatives
                            .iter()
                            .any(|keyword| normalized.contains(*keyword))
                    })
                    .count();
                fraction_score(matches, expected.len())
            }
        }
    }
}

pub fn quest_stage(quest: QuestId, index: u8) -> Option<QuestStage> {
    let stage = match (quest, index) {
        (QuestId::RsaWorkshop, 0) => QuestStage {
            quest,
            index,
            title: "Keygen arithmetic",
            prompt: "TOY RSA: p=5 and q=11 are primes. Compute n=p*q, phi=(p-1)(q-1), and d=inverse(3 mod phi). Answer only: n phi d",
            synthesis: "The small values are for learning only; real RSA needs large vetted parameters and safe libraries.",
            scoring: ScoringRule::Integers(&[55, 40, 27]),
        },
        (QuestId::RsaWorkshop, 1) => QuestStage {
            quest,
            index,
            title: "Roles: encrypt versus sign",
            prompt: "ROLE DECK: explain the four roles using all six terms: public, private, encrypt, decrypt, sign, verify.",
            synthesis: "Encryption targets confidentiality; signatures target authenticity/integrity. The key directions are related but the security goals differ.",
            scoring: ScoringRule::Keywords(&[
                "public", "private", "encrypt", "decrypt", "sign", "verify",
            ]),
        },
        (QuestId::RsaWorkshop, 2) => QuestStage {
            quest,
            index,
            title: "Textbook RSA hazard",
            prompt: "FAILURE ANALYSIS: explain why textbook RSA is unsafe using: padding, random, OAEP, textbook. Do not propose attacks; name the defensive concept.",
            synthesis: "Production encryption uses standardized randomized padding/encapsulation; never invent a raw textbook-RSA protocol.",
            scoring: ScoringRule::Keywords(&["padding", "random", "oaep", "textbook"]),
        },
        (QuestId::RsaWorkshop, 3) => QuestStage {
            quest,
            index,
            title: "Signed wall provenance",
            prompt: "CROSS-DOMAIN: a graffiti crew publishes build provenance from code. Connect signature, fingerprint, trust, hybrid, graffiti, coding in one short answer.",
            synthesis: "A signature can bind provenance to a key, a fingerprint helps compare key identity, and social trust/key distribution still needs an explicit policy. Hybrid encryption keeps bulk data symmetric.",
            scoring: ScoringRule::Keywords(&[
                "signature",
                "fingerprint",
                "trust",
                "hybrid",
                "graffiti",
                "coding",
            ]),
        },
        (QuestId::ElGamalRelay, 0) => QuestStage {
            quest,
            index,
            title: "Discrete-log group warmup",
            prompt: "TOY ELGAMAL: in the multiplicative group mod 23, g=5 and private x=6. Compute public y=g^x mod 23. Answer one integer.",
            synthesis: "This tiny group is transparent practice arithmetic, not a production security parameter.",
            scoring: ScoringRule::Integers(&[8]),
        },
        (QuestId::ElGamalRelay, 1) => QuestStage {
            quest,
            index,
            title: "Probabilistic encryption pair",
            prompt: "TOY ELGAMAL: p=23, g=5, public y=8, message m=10, ephemeral k=3. Compute c1=g^k mod p and c2=m*y^k mod p. Answer: c1 c2",
            synthesis: "ElGamal encryption is probabilistic because fresh ephemeral randomness changes the ciphertext even for the same message.",
            scoring: ScoringRule::Integers(&[10, 14]),
        },
        (QuestId::ElGamalRelay, 2) => QuestStage {
            quest,
            index,
            title: "Nonce-reuse hazard",
            prompt: "FAILURE ANALYSIS: explain safe ElGamal ephemeral handling using all four terms: fresh, ephemeral, random, reuse.",
            synthesis: "Reusing or predictably generating an ephemeral secret can destroy the intended security properties; fresh randomness is mandatory.",
            scoring: ScoringRule::Keywords(&["fresh", "ephemeral", "random", "reuse"]),
        },
        (QuestId::ElGamalRelay, 3) => QuestStage {
            quest,
            index,
            title: "Authenticated exchange and forward secrecy",
            prompt: "TRUST/IDENTITY: distinguish authenticated key exchange from plain encryption using: authenticate, identity, ephemeral, forward secrecy, hybrid.",
            synthesis: "Authentication binds the exchange to identity; ephemeral session secrets can provide forward secrecy when the protocol is designed for it. Long-term public-key encryption alone does not automatically provide forward secrecy.",
            scoring: ScoringRule::Keywords(&[
                "authenticate",
                "identity",
                "ephemeral",
                "forward secrecy",
                "hybrid",
            ]),
        },
        (QuestId::PublicKeySynthesis, 0) => QuestStage {
            quest,
            index,
            title: "Identity, fingerprints, and distribution",
            prompt: "SYNTHESIS: connect signature, fingerprint, key distribution, and trust. Explain why a fingerprint alone does not establish who owns a key.",
            synthesis: "Signatures bind statements to keys, fingerprints compactly identify keys, and key distribution still needs an explicit trust/authentication policy.",
            scoring: ScoringRule::Keywords(&[
                "signature",
                "fingerprint",
                "key distribution",
                "trust",
            ]),
        },
        (QuestId::PublicKeySynthesis, 1) => QuestStage {
            quest,
            index,
            title: "Authenticated exchange",
            prompt: "SYNTHESIS: distinguish authenticated exchange from encryption using all four terms: authenticate, identity, exchange, encryption.",
            synthesis: "Encryption can protect secrecy without proving peer identity. Authenticated exchange adds an identity-binding mechanism to the key agreement.",
            scoring: ScoringRule::Keywords(&[
                "authenticate",
                "identity",
                "exchange",
                "encryption",
            ]),
        },
        (QuestId::PublicKeySynthesis, 2) => QuestStage {
            quest,
            index,
            title: "Forward-secrecy boundary",
            prompt: "SYNTHESIS: distinguish ephemeral session secrets from long-term keys using: ephemeral, session, forward secrecy, long-term.",
            synthesis: "Forward secrecy is a protocol property normally built from ephemeral session secrets; long-term public-key encryption does not grant it automatically.",
            scoring: ScoringRule::Keywords(&[
                "ephemeral",
                "session",
                "forward secrecy",
                "long-term",
            ]),
        },
        (QuestId::PublicKeySynthesis, 3) => QuestStage {
            quest,
            index,
            title: "Hybrid system map",
            prompt: "SYNTHESIS: explain a hybrid design using: asymmetric, symmetric, bulk, authenticated, trust, key distribution.",
            synthesis: "A common design authenticates and establishes key material with public-key mechanisms, then protects bulk traffic with symmetric cryptography under an explicit trust/distribution model.",
            scoring: ScoringRule::Keywords(&[
                "asymmetric",
                "symmetric",
                "bulk",
                "authenticated",
                "trust",
                "key distribution",
            ]),
        },
        (QuestId::InstitutionalReasoning, 0) => QuestStage {
            quest,
            index,
            title: "Authenticated record versus entitlement",
            prompt: "INSTITUTIONAL REASONING: a registry proves a record is authentic and bound to the represented identity. Explain why that does not by itself establish legitimate entitlement or eligibility. Address provenance/identity, legitimacy, and entitlement/eligibility; philosopher names are optional.",
            synthesis: "Authentication can settle provenance and identity binding without settling institutional legitimacy or entitlement. Schmitt's decision/authority problem helps frame who can decide, but it does not turn a valid signature into a normative entitlement by itself.",
            scoring: ScoringRule::ConceptGroups(&[
                &["authentic", "authenticated", "provenance", "signature"],
                &["identity", "binding"],
                &["legitimacy", "legitimate"],
                &["entitlement", "eligibility"],
            ]),
        },
        (QuestId::InstitutionalReasoning, 1) => QuestStage {
            quest,
            index,
            title: "Assent versus materially uncoerced consent",
            prompt: "INSTITUTIONAL REASONING: a person formally assents to a signed compact while access to basic services depends on accepting it. Distinguish assent from materially uncoerced consent by discussing voluntariness, material bargaining conditions, and meaningful refusal or exit. Philosopher names are optional.",
            synthesis: "Marx foregrounds material power beneath formal exchange; Rand's defense of contract foregrounds voluntary exchange and meaningful choice. Their projects differ sharply, but neither makes the bare fact of a signature sufficient evidence that material refusal was actually available.",
            scoring: ScoringRule::ConceptGroups(&[
                &["assent", "signature", "signed"],
                &["consent", "voluntary", "voluntariness"],
                &["material", "bargaining", "conditions", "power"],
                &["refusal", "refuse", "exit", "choice"],
            ]),
        },
        (QuestId::InstitutionalReasoning, 2) => QuestStage {
            quest,
            index,
            title: "Emergency necessity versus permanent authority",
            prompt: "INSTITUTIONAL REASONING: an authentic emergency order addresses a real necessity. Explain why necessity may justify a bounded temporary measure without proving permanent authority. Include an institutional limit such as sunset, review, appeal, or scope.",
            synthesis: "Schmitt spotlights the political problem of who decides on an exception; that diagnosis is not itself an endorsement of permanent emergency rule. Camus's concern with revolt and limits supplies a different tension: action under necessity can still affirm boundaries and a common measure.",
            scoring: ScoringRule::ConceptGroups(&[
                &["emergency", "necessity", "necessary"],
                &["temporary", "bounded", "limited"],
                &["authority", "power"],
                &["sunset", "review", "appeal", "scope", "limit"],
            ]),
        },
        (QuestId::InstitutionalReasoning, 3) => QuestStage {
            quest,
            index,
            title: "Situated responsibility under constraint",
            prompt: "INSTITUTIONAL REASONING: choices are constrained by emergency, dependency, and institutions. Explain how situated agency can remain responsible without pretending constraints disappear, and name a limit or solidarity obligation that follows from the choice.",
            synthesis: "Sartre's situated freedom keeps responsibility in view without denying concrete situation. Camus's language of revolt, solidarity, and limits supplies a complementary check against treating constraint as permission for limitless action. The game uses these as tensions, not as endorsements of one fictional settlement.",
            scoring: ScoringRule::ConceptGroups(&[
                &["constraint", "constrained", "situation", "situated"],
                &["agency", "freedom", "choice"],
                &["responsibility", "responsible"],
                &["limit", "solidarity", "obligation", "measure"],
            ]),
        },
        _ => return None,
    };
    Some(stage)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestProgress {
    stage: u8,
    best_scores: [u8; QUEST_STAGE_COUNT],
    completed: bool,
}

impl QuestProgress {
    pub const fn new() -> Self {
        Self {
            stage: 0,
            best_scores: [0; QUEST_STAGE_COUNT],
            completed: false,
        }
    }

    pub const fn stage(&self) -> u8 {
        self.stage
    }

    pub const fn completed(&self) -> bool {
        self.completed
    }

    pub fn best_score(&self, stage: u8) -> Option<u8> {
        self.best_scores.get(usize::from(stage)).copied()
    }

    fn record(&mut self, score: u8) -> (u8, u8, bool, bool) {
        let index = usize::from(self.stage);
        let previous_best = self.best_scores[index];
        let new_best = previous_best.max(score);
        self.best_scores[index] = new_best;
        let reward_score = new_best.saturating_sub(previous_best);
        let advanced = score >= PASSING_SCORE;
        let mut completed_now = false;
        if advanced {
            self.stage += 1;
            if usize::from(self.stage) >= QUEST_STAGE_COUNT {
                self.completed = true;
                completed_now = true;
            }
        }
        (previous_best, reward_score, advanced, completed_now)
    }
}

impl Default for QuestProgress {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CryptoQuestState {
    active: Option<QuestId>,
    rsa: QuestProgress,
    elgamal: QuestProgress,
    synthesis: QuestProgress,
    institutional: QuestProgress,
}

impl CryptoQuestState {
    pub const fn new() -> Self {
        Self {
            active: None,
            rsa: QuestProgress::new(),
            elgamal: QuestProgress::new(),
            synthesis: QuestProgress::new(),
            institutional: QuestProgress::new(),
        }
    }

    pub const fn active(&self) -> Option<QuestId> {
        self.active
    }

    pub fn progress(&self, quest: QuestId) -> &QuestProgress {
        match quest {
            QuestId::RsaWorkshop => &self.rsa,
            QuestId::ElGamalRelay => &self.elgamal,
            QuestId::PublicKeySynthesis => &self.synthesis,
            QuestId::InstitutionalReasoning => &self.institutional,
        }
    }

    fn progress_mut(&mut self, quest: QuestId) -> &mut QuestProgress {
        match quest {
            QuestId::RsaWorkshop => &mut self.rsa,
            QuestId::ElGamalRelay => &mut self.elgamal,
            QuestId::PublicKeySynthesis => &mut self.synthesis,
            QuestId::InstitutionalReasoning => &mut self.institutional,
        }
    }

    pub fn activate(&mut self, quest: QuestId) -> Option<QuestStage> {
        self.active = Some(quest);
        let progress = self.progress(quest);
        quest_stage(quest, progress.stage())
    }

    pub fn submit(&mut self, answer: &str, confidence: u8) -> Result<QuestAttempt, QuestError> {
        if confidence > 100 {
            return Err(QuestError::InvalidConfidence(confidence));
        }
        let quest = self.active.ok_or(QuestError::NoActiveQuest)?;
        let stage_index = self.progress(quest).stage();
        let stage = quest_stage(quest, stage_index).ok_or(QuestError::QuestComplete(quest))?;
        let score = stage.score(answer);
        let (previous_best, reward_score, advanced, completed_now) =
            self.progress_mut(quest).record(score);
        let next_stage = quest_stage(quest, self.progress(quest).stage());
        Ok(QuestAttempt {
            quest,
            stage_index,
            stage_title: stage.title,
            score,
            previous_best,
            reward_score,
            confidence,
            advanced,
            completed_now,
            next_stage,
        })
    }
}

impl Default for CryptoQuestState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuestAttempt {
    pub quest: QuestId,
    pub stage_index: u8,
    pub stage_title: &'static str,
    pub score: u8,
    pub previous_best: u8,
    pub reward_score: u8,
    pub confidence: u8,
    pub advanced: bool,
    pub completed_now: bool,
    pub next_stage: Option<QuestStage>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LearningEvent {
    pub event_sequence: u64,
    pub quest: QuestId,
    pub stage_index: u8,
    pub score: u8,
    pub confidence: u8,
    pub mastery_before: u16,
    pub mastery_after: u16,
    pub xp_delta: u32,
    pub insight_delta: u32,
    pub cipher_parts_delta: u32,
    pub trust_marks_delta: u32,
    pub reputation_delta: u32,
    pub advanced: bool,
    pub quest_completed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReviewCardId {
    pub quest: QuestId,
    pub stage_index: u8,
}

impl ReviewCardId {
    pub const fn new(quest: QuestId, stage_index: u8) -> Self {
        Self { quest, stage_index }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReviewCard {
    pub id: ReviewCardId,
    pub repetitions: u8,
    pub interval_events: u16,
    pub due_event_sequence: u64,
    pub last_score: u8,
    pub last_confidence: u8,
    pub last_mastery: u16,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReviewSchedule {
    cards: BTreeMap<ReviewCardId, ReviewCard>,
    last_event_sequence: u64,
}

impl ReviewSchedule {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    pub const fn last_event_sequence(&self) -> u64 {
        self.last_event_sequence
    }

    pub fn cards(&self) -> impl Iterator<Item = &ReviewCard> {
        self.cards.values()
    }

    pub(crate) fn from_federation_snapshot(
        cards: Vec<ReviewCard>,
        last_event_sequence: u64,
    ) -> Result<Self, ReviewScheduleError> {
        if cards.len() > REVIEW_CARD_LIMIT {
            return Err(ReviewScheduleError::CapacityExceeded(REVIEW_CARD_LIMIT));
        }
        let mut map = BTreeMap::new();
        for card in cards {
            if usize::from(card.id.stage_index) >= QUEST_STAGE_COUNT {
                return Err(ReviewScheduleError::StageOutOfRange(card.id.stage_index));
            }
            if card.repetitions == 0
                || card.interval_events == 0
                || card.interval_events > MAX_REVIEW_INTERVAL_EVENTS
                || card.last_score > 100
                || card.last_confidence > 100
                || card.last_mastery > 10_000
                || card.due_event_sequence == 0
            {
                return Err(ReviewScheduleError::InvalidSnapshot(
                    "review card fields are outside deterministic bounds",
                ));
            }
            if map.insert(card.id, card).is_some() {
                return Err(ReviewScheduleError::InvalidSnapshot(
                    "review snapshot repeats a card id",
                ));
            }
        }
        Ok(Self {
            cards: map,
            last_event_sequence,
        })
    }

    pub fn apply_learning_event(
        &mut self,
        event: &LearningEvent,
    ) -> Result<(), ReviewScheduleError> {
        if usize::from(event.stage_index) >= QUEST_STAGE_COUNT {
            return Err(ReviewScheduleError::StageOutOfRange(event.stage_index));
        }
        if event.event_sequence <= self.last_event_sequence {
            return Err(ReviewScheduleError::NonMonotonicEvent {
                after: self.last_event_sequence,
                got: event.event_sequence,
            });
        }

        let id = ReviewCardId::new(event.quest, event.stage_index);
        if !self.cards.contains_key(&id) && self.cards.len() >= REVIEW_CARD_LIMIT {
            return Err(ReviewScheduleError::CapacityExceeded(REVIEW_CARD_LIMIT));
        }

        let previous = self.cards.get(&id).copied();
        let interval_events = next_review_interval(previous, event);
        let card = ReviewCard {
            id,
            repetitions: previous
                .map(|card| card.repetitions.saturating_add(1))
                .unwrap_or(1),
            interval_events,
            due_event_sequence: event
                .event_sequence
                .saturating_add(u64::from(interval_events)),
            last_score: event.score,
            last_confidence: event.confidence,
            last_mastery: event.mastery_after,
        };
        self.cards.insert(id, card);
        self.last_event_sequence = event.event_sequence;
        Ok(())
    }

    pub fn replay(events: &[LearningEvent]) -> Result<Self, ReviewScheduleError> {
        let mut schedule = Self::new();
        for event in events {
            schedule.apply_learning_event(event)?;
        }
        Ok(schedule)
    }

    pub fn due_at(&self, event_sequence: u64) -> Vec<ReviewCard> {
        let mut due: Vec<ReviewCard> = self
            .cards
            .values()
            .copied()
            .filter(|card| card.due_event_sequence <= event_sequence)
            .collect();
        due.sort_by_key(|card| (card.due_event_sequence, card.id));
        due
    }

    pub fn next(&self, event_sequence: u64) -> Option<ReviewCard> {
        self.due_at(event_sequence).into_iter().next().or_else(|| {
            self.cards
                .values()
                .copied()
                .min_by_key(|card| (card.due_event_sequence, card.id))
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewScheduleError {
    StageOutOfRange(u8),
    NonMonotonicEvent { after: u64, got: u64 },
    CapacityExceeded(usize),
    InvalidSnapshot(&'static str),
}

impl fmt::Display for ReviewScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StageOutOfRange(stage) => write!(f, "review stage {stage} is out of range"),
            Self::NonMonotonicEvent { after, got } => {
                write!(
                    f,
                    "learning event {got} is not newer than replay cursor {after}"
                )
            }
            Self::CapacityExceeded(limit) => write!(f, "review-card limit {limit} exceeded"),
            Self::InvalidSnapshot(message) => write!(f, "invalid review snapshot: {message}"),
        }
    }
}

impl std::error::Error for ReviewScheduleError {}

fn next_review_interval(previous: Option<ReviewCard>, event: &LearningEvent) -> u16 {
    if event.score < PASSING_SCORE {
        return 1;
    }

    let mastery_spacing = match event.mastery_after {
        0..=3_499 => 2,
        3_500..=6_499 => 4,
        6_500..=8_999 => 6,
        _ => 8,
    };
    let confidence_spacing = match event.confidence {
        0..=49 => 1,
        50..=79 => 2,
        _ => 4,
    };
    let base = mastery_spacing + confidence_spacing;
    let grown = previous
        .map(|card| card.interval_events.saturating_mul(2))
        .unwrap_or(base);
    base.max(grown).min(MAX_REVIEW_INTERVAL_EVENTS)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestError {
    NoActiveQuest,
    QuestComplete(QuestId),
    InvalidConfidence(u8),
}

impl fmt::Display for QuestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoActiveQuest => write!(
                f,
                "no active quest; use 'quest rsa', 'quest elgamal', 'quest synthesis', or an unlocked 'quest institutional' at the Key Exchange Lab"
            ),
            Self::QuestComplete(quest) => write!(f, "{} is already complete", quest.label()),
            Self::InvalidConfidence(value) => {
                write!(f, "confidence must be 0..=100, got {value}")
            }
        }
    }
}

impl std::error::Error for QuestError {}

pub fn topic_catalog() -> String {
    KnowledgeTopic::ALL
        .iter()
        .map(|topic| format!("{}: {}", topic.key(), topic.learning_focus()))
        .collect::<Vec<_>>()
        .join(" | ")
}

pub fn curriculum_summary() -> &'static str {
    "PKC CORE: modular arithmetic/primes/groups/inverses/exponentiation | public/private roles + threat models | RSA keygen + encryption/signatures + padding/textbook hazards | ElGamal discrete-log groups + probabilistic encryption + fresh ephemeral randomness | signatures/fingerprints/key distribution/trust | authenticated exchange + forward-secrecy distinctions + hybrid encryption | synthesis across identity, distribution, session secrecy, and bulk-data protection | ACT-II INSTITUTIONAL REASONING: authenticated provenance != legitimate entitlement | formal assent != materially uncoerced consent | emergency necessity != permanent authority | situated responsibility and limits under constraint"
}

fn unsigned_integers(input: &str) -> Vec<u64> {
    input
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

fn fraction_score(matches: usize, total: usize) -> u8 {
    if total == 0 {
        return 0;
    }
    u8::try_from((matches * 100) / total).unwrap_or(100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rsa_toy_arithmetic_scores_components_for_partial_credit() {
        let stage = quest_stage(QuestId::RsaWorkshop, 0).unwrap();
        assert_eq!(stage.score("55 40 27"), 100);
        assert_eq!(stage.score("55 40 9"), 66);
        assert_eq!(stage.score("55 99 9"), 33);
    }

    #[test]
    fn quest_progress_only_rewards_improved_attempts() {
        let mut state = CryptoQuestState::new();
        state.activate(QuestId::RsaWorkshop);
        let first = state.submit("55 99 9", 40).unwrap();
        assert_eq!(first.score, 33);
        assert_eq!(first.reward_score, 33);
        assert!(!first.advanced);

        let repeated = state.submit("55 99 9", 40).unwrap();
        assert_eq!(repeated.reward_score, 0);

        let improved = state.submit("55 40 9", 70).unwrap();
        assert_eq!(improved.score, 66);
        assert_eq!(improved.reward_score, 33);
        assert!(improved.advanced);
        assert_eq!(state.progress(QuestId::RsaWorkshop).stage(), 1);
    }
}
