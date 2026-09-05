use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::world::WorldRules;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProposalId(pub u64);

impl fmt::Display for ProposalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoteChoice {
    Yes,
    No,
    Abstain,
}

impl VoteChoice {
    pub fn from_key(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "yes" | "y" | "for" => Some(Self::Yes),
            "no" | "n" | "against" => Some(Self::No),
            "abstain" | "a" => Some(Self::Abstain),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VotingRule {
    SimpleMajority { quorum: usize },
    SuperMajority { quorum: usize, percent: u8 },
}

impl VotingRule {
    pub const fn default_local() -> Self {
        Self::SimpleMajority { quorum: 1 }
    }

    fn quorum(self) -> usize {
        match self {
            Self::SimpleMajority { quorum } | Self::SuperMajority { quorum, .. } => quorum,
        }
    }

    fn passes(self, yes: usize, no: usize) -> bool {
        match self {
            Self::SimpleMajority { .. } => yes > no,
            Self::SuperMajority { percent, .. } => {
                let decisive = yes + no;
                decisive > 0 && yes * 100 >= decisive * usize::from(percent)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleChange {
    MaxEditCells(usize),
    MaxFillCells(usize),
    ProtectedMargin(i32),
    PublicBuild(bool),
}

impl RuleChange {
    pub fn parse(key: &str, value: &str) -> Result<Self, GovernanceError> {
        match key.to_ascii_lowercase().as_str() {
            "max-edit" | "max-edit-cells" => {
                value.parse::<usize>().map(Self::MaxEditCells).map_err(|_| {
                    GovernanceError::InvalidRuleValue("max-edit expects an integer".into())
                })
            }
            "max-fill" | "max-fill-cells" => {
                value.parse::<usize>().map(Self::MaxFillCells).map_err(|_| {
                    GovernanceError::InvalidRuleValue("max-fill expects an integer".into())
                })
            }
            "margin" | "protected-margin" => value
                .parse::<i32>()
                .map(Self::ProtectedMargin)
                .map_err(|_| GovernanceError::InvalidRuleValue("margin expects an integer".into())),
            "public-build" => match value.to_ascii_lowercase().as_str() {
                "on" | "true" | "yes" | "1" => Ok(Self::PublicBuild(true)),
                "off" | "false" | "no" | "0" => Ok(Self::PublicBuild(false)),
                _ => Err(GovernanceError::InvalidRuleValue(
                    "public-build expects on/off".into(),
                )),
            },
            _ => Err(GovernanceError::UnknownRule(key.to_string())),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::MaxEditCells(_) => "max-edit-cells",
            Self::MaxFillCells(_) => "max-fill-cells",
            Self::ProtectedMargin(_) => "protected-margin",
            Self::PublicBuild(_) => "public-build",
        }
    }

    pub fn value_label(self) -> String {
        match self {
            Self::MaxEditCells(value) | Self::MaxFillCells(value) => value.to_string(),
            Self::ProtectedMargin(value) => value.to_string(),
            Self::PublicBuild(value) => value.to_string(),
        }
    }

    fn validate(self) -> Result<(), GovernanceError> {
        match self {
            Self::MaxEditCells(value) if !(1..=4096).contains(&value) => Err(
                GovernanceError::InvalidRuleValue("max-edit-cells must be 1..=4096".into()),
            ),
            Self::MaxFillCells(value) if !(1..=4096).contains(&value) => Err(
                GovernanceError::InvalidRuleValue("max-fill-cells must be 1..=4096".into()),
            ),
            Self::ProtectedMargin(value) if !(0..=8).contains(&value) => Err(
                GovernanceError::InvalidRuleValue("protected-margin must be 0..=8".into()),
            ),
            _ => Ok(()),
        }
    }

    pub fn apply(self, rules: &mut WorldRules) {
        match self {
            Self::MaxEditCells(value) => rules.max_edit_cells = value,
            Self::MaxFillCells(value) => rules.max_fill_cells = value,
            Self::ProtectedMargin(value) => rules.protected_margin = value,
            Self::PublicBuild(value) => rules.public_build = value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProposalStatus {
    Open,
    Accepted,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub id: ProposalId,
    pub proposer: String,
    pub change: RuleChange,
    pub voting_rule: VotingRule,
    pub eligible_voters: BTreeSet<String>,
    pub votes: BTreeMap<String, VoteChoice>,
    pub status: ProposalStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tally {
    pub yes: usize,
    pub no: usize,
    pub abstain: usize,
    pub eligible: usize,
    pub quorum: usize,
}

impl Proposal {
    pub fn tally(&self) -> Tally {
        let mut yes = 0;
        let mut no = 0;
        let mut abstain = 0;
        for choice in self.votes.values() {
            match choice {
                VoteChoice::Yes => yes += 1,
                VoteChoice::No => no += 1,
                VoteChoice::Abstain => abstain += 1,
            }
        }
        Tally {
            yes,
            no,
            abstain,
            eligible: self.eligible_voters.len(),
            quorum: self.voting_rule.quorum(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GovernanceEvent {
    pub event_sequence: u64,
    pub proposal_id: ProposalId,
    pub base_revision: u64,
    pub revision: u64,
    pub change: RuleChange,
    pub accepted: bool,
    pub tally: Tally,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GovernanceState {
    revision: u64,
    history_base_revision: u64,
    history_base_rules: WorldRules,
    next_proposal: u64,
    next_event: u64,
    electorate: BTreeSet<String>,
    proposals: BTreeMap<ProposalId, Proposal>,
    events: Vec<GovernanceEvent>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FederationGovernanceSnapshot {
    pub revision: u64,
    pub history_base_revision: u64,
    pub history_base_rules: WorldRules,
    pub next_proposal: u64,
    pub next_event: u64,
    pub electorate: BTreeSet<String>,
    pub proposals: BTreeMap<ProposalId, Proposal>,
    pub events: Vec<GovernanceEvent>,
}

impl GovernanceState {
    pub fn new<I, S>(voters: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            revision: 0,
            history_base_revision: 0,
            history_base_rules: WorldRules::default(),
            next_proposal: 1,
            next_event: 1,
            electorate: voters.into_iter().map(Into::into).collect(),
            proposals: BTreeMap::new(),
            events: Vec::new(),
        }
    }

    pub fn starter() -> Self {
        Self::new(["local-player"])
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub fn electorate(&self) -> &BTreeSet<String> {
        &self.electorate
    }

    pub fn proposals(&self) -> impl Iterator<Item = &Proposal> {
        self.proposals.values()
    }

    pub fn proposal(&self, id: ProposalId) -> Option<&Proposal> {
        self.proposals.get(&id)
    }

    pub fn events(&self) -> &[GovernanceEvent] {
        &self.events
    }

    /// Reconstruct the exact rule deck authorized by accepted governance
    /// history at `revision` rather than trusting the world's current rules.
    pub fn rules_at_revision(&self, revision: u64) -> Result<WorldRules, GovernanceError> {
        if revision < self.history_base_revision || revision > self.revision {
            return Err(GovernanceError::HistoricalRevisionUnavailable {
                requested: revision,
                earliest: self.history_base_revision,
                current: self.revision,
            });
        }

        let mut current_revision = self.history_base_revision;
        let mut rules = self.history_base_rules;
        if revision == current_revision {
            return Ok(rules);
        }
        for event in &self.events {
            if event.base_revision != current_revision
                || event.revision != current_revision.saturating_add(1)
            {
                return Err(GovernanceError::InvalidSnapshot(
                    "governance history is not a contiguous rule-revision chain",
                ));
            }
            if event.accepted {
                event.change.apply(&mut rules);
            }
            current_revision = event.revision;
            if current_revision == revision {
                return Ok(rules);
            }
        }

        Err(GovernanceError::HistoricalRevisionUnavailable {
            requested: revision,
            earliest: self.history_base_revision,
            current: self.revision,
        })
    }

    pub(crate) fn federation_snapshot(&self, event_limit: usize) -> FederationGovernanceSnapshot {
        let start = self.events.len().saturating_sub(event_limit);
        let mut history_base_revision = self.history_base_revision;
        let mut history_base_rules = self.history_base_rules;
        for event in &self.events[..start] {
            debug_assert_eq!(event.base_revision, history_base_revision);
            debug_assert_eq!(event.revision, history_base_revision.saturating_add(1));
            if event.accepted {
                event.change.apply(&mut history_base_rules);
            }
            history_base_revision = event.revision;
        }
        FederationGovernanceSnapshot {
            revision: self.revision,
            history_base_revision,
            history_base_rules,
            next_proposal: self.next_proposal,
            next_event: self.next_event,
            electorate: self.electorate.clone(),
            proposals: self.proposals.clone(),
            events: self.events[start..].to_vec(),
        }
    }

    pub(crate) fn from_federation_snapshot(
        snapshot: FederationGovernanceSnapshot,
    ) -> Result<Self, GovernanceError> {
        if snapshot.next_proposal == 0 || snapshot.next_event == 0 || snapshot.electorate.is_empty()
        {
            return Err(GovernanceError::InvalidSnapshot(
                "governance counters/electorate are invalid",
            ));
        }
        if snapshot.history_base_revision > snapshot.revision {
            return Err(GovernanceError::InvalidSnapshot(
                "governance history base is ahead of current revision",
            ));
        }
        if !valid_rule_deck(snapshot.history_base_rules) {
            return Err(GovernanceError::InvalidSnapshot(
                "governance history base rules are outside supported bounds",
            ));
        }
        let max_proposal = snapshot.proposals.keys().map(|id| id.0).max().unwrap_or(0);
        if snapshot.next_proposal <= max_proposal {
            return Err(GovernanceError::InvalidSnapshot(
                "next proposal id does not follow retained proposals",
            ));
        }
        for (id, proposal) in &snapshot.proposals {
            if proposal.id != *id || proposal.id.0 == 0 {
                return Err(GovernanceError::InvalidSnapshot(
                    "proposal identity is inconsistent",
                ));
            }
            proposal.change.validate()?;
            let quorum = proposal.voting_rule.quorum();
            if quorum == 0 || quorum > proposal.eligible_voters.len() {
                return Err(GovernanceError::InvalidVotingRule);
            }
            if !proposal.eligible_voters.contains(&proposal.proposer)
                || proposal
                    .votes
                    .keys()
                    .any(|voter| !proposal.eligible_voters.contains(voter))
            {
                return Err(GovernanceError::InvalidSnapshot(
                    "proposal electorate/votes are inconsistent",
                ));
            }
        }

        let mut expected_revision = snapshot.history_base_revision;
        let mut previous_event_sequence = None;
        for event in &snapshot.events {
            event.change.validate()?;
            if event.event_sequence == 0
                || event.proposal_id.0 == 0
                || event.base_revision != expected_revision
                || event.revision != expected_revision.saturating_add(1)
                || event.revision > snapshot.revision
            {
                return Err(GovernanceError::InvalidSnapshot(
                    "governance audit event is malformed",
                ));
            }
            if let Some(previous) = previous_event_sequence {
                if event.event_sequence <= previous {
                    return Err(GovernanceError::InvalidSnapshot(
                        "governance audit tail is not monotonic",
                    ));
                }
            }
            previous_event_sequence = Some(event.event_sequence);
            expected_revision = event.revision;
        }
        if expected_revision != snapshot.revision {
            return Err(GovernanceError::InvalidSnapshot(
                "governance audit tail does not reach current revision",
            ));
        }
        if snapshot
            .events
            .last()
            .is_some_and(|event| event.event_sequence >= snapshot.next_event)
        {
            return Err(GovernanceError::InvalidSnapshot(
                "next governance event does not follow audit tail",
            ));
        }

        Ok(Self {
            revision: snapshot.revision,
            history_base_revision: snapshot.history_base_revision,
            history_base_rules: snapshot.history_base_rules,
            next_proposal: snapshot.next_proposal,
            next_event: snapshot.next_event,
            electorate: snapshot.electorate,
            proposals: snapshot.proposals,
            events: snapshot.events,
        })
    }

    pub fn propose(
        &mut self,
        proposer: &str,
        change: RuleChange,
        voting_rule: VotingRule,
    ) -> Result<ProposalId, GovernanceError> {
        if !self.electorate.contains(proposer) {
            return Err(GovernanceError::IneligibleVoter(proposer.to_string()));
        }
        change.validate()?;
        if voting_rule.quorum() == 0 || voting_rule.quorum() > self.electorate.len() {
            return Err(GovernanceError::InvalidVotingRule);
        }
        if let VotingRule::SuperMajority { percent, .. } = voting_rule {
            if !(51..=100).contains(&percent) {
                return Err(GovernanceError::InvalidVotingRule);
            }
        }

        let id = ProposalId(self.next_proposal);
        self.next_proposal += 1;
        self.proposals.insert(
            id,
            Proposal {
                id,
                proposer: proposer.to_string(),
                change,
                voting_rule,
                eligible_voters: self.electorate.clone(),
                votes: BTreeMap::new(),
                status: ProposalStatus::Open,
            },
        );
        Ok(id)
    }

    pub fn vote(
        &mut self,
        id: ProposalId,
        voter: &str,
        choice: VoteChoice,
    ) -> Result<(), GovernanceError> {
        let proposal = self
            .proposals
            .get_mut(&id)
            .ok_or(GovernanceError::UnknownProposal(id))?;
        if proposal.status != ProposalStatus::Open {
            return Err(GovernanceError::ProposalClosed(id));
        }
        if !proposal.eligible_voters.contains(voter) {
            return Err(GovernanceError::IneligibleVoter(voter.to_string()));
        }
        if proposal.votes.contains_key(voter) {
            return Err(GovernanceError::DuplicateVote(voter.to_string()));
        }
        proposal.votes.insert(voter.to_string(), choice);
        Ok(())
    }

    pub fn resolve(
        &mut self,
        id: ProposalId,
        rules: &mut WorldRules,
    ) -> Result<GovernanceEvent, GovernanceError> {
        let proposal = self
            .proposals
            .get_mut(&id)
            .ok_or(GovernanceError::UnknownProposal(id))?;
        if proposal.status != ProposalStatus::Open {
            return Err(GovernanceError::ProposalClosed(id));
        }
        let tally = proposal.tally();
        let participation = tally.yes + tally.no + tally.abstain;
        if participation < tally.quorum {
            return Err(GovernanceError::QuorumNotMet {
                have: participation,
                need: tally.quorum,
            });
        }

        let accepted = proposal.voting_rule.passes(tally.yes, tally.no);
        proposal.status = if accepted {
            ProposalStatus::Accepted
        } else {
            ProposalStatus::Rejected
        };
        if accepted {
            proposal.change.apply(rules);
        }
        let event = GovernanceEvent {
            event_sequence: self.next_event,
            proposal_id: id,
            base_revision: self.revision,
            revision: self.revision + 1,
            change: proposal.change,
            accepted,
            tally,
        };
        self.next_event += 1;
        self.revision += 1;
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn apply_event(
        &mut self,
        event: &GovernanceEvent,
        rules: &mut WorldRules,
    ) -> Result<(), GovernanceError> {
        if event.base_revision != self.revision || event.revision != self.revision + 1 {
            return Err(GovernanceError::RevisionMismatch {
                local: self.revision,
                base: event.base_revision,
                incoming: event.revision,
            });
        }
        event.change.validate()?;
        if event.accepted {
            event.change.apply(rules);
        }
        self.revision = event.revision;
        self.next_event = self.next_event.max(event.event_sequence.saturating_add(1));
        self.events.push(event.clone());
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GovernanceError {
    UnknownRule(String),
    InvalidRuleValue(String),
    InvalidVotingRule,
    UnknownProposal(ProposalId),
    ProposalClosed(ProposalId),
    IneligibleVoter(String),
    DuplicateVote(String),
    QuorumNotMet {
        have: usize,
        need: usize,
    },
    RevisionMismatch {
        local: u64,
        base: u64,
        incoming: u64,
    },
    HistoricalRevisionUnavailable {
        requested: u64,
        earliest: u64,
        current: u64,
    },
    InvalidSnapshot(&'static str),
}

impl fmt::Display for GovernanceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownRule(rule) => write!(f, "unknown governable rule '{rule}'"),
            Self::InvalidRuleValue(message) => write!(f, "invalid rule value: {message}"),
            Self::InvalidVotingRule => write!(f, "invalid voting rule for current electorate"),
            Self::UnknownProposal(id) => write!(f, "unknown proposal {id}"),
            Self::ProposalClosed(id) => write!(f, "proposal {id} is already closed"),
            Self::IneligibleVoter(voter) => {
                write!(f, "'{voter}' is not eligible for this proposal")
            }
            Self::DuplicateVote(voter) => write!(f, "'{voter}' already voted on this proposal"),
            Self::QuorumNotMet { have, need } => write!(f, "quorum not met: {have}/{need}"),
            Self::RevisionMismatch {
                local,
                base,
                incoming,
            } => write!(
                f,
                "governance revision mismatch: local={local} base={base} incoming={incoming}"
            ),
            Self::HistoricalRevisionUnavailable {
                requested,
                earliest,
                current,
            } => write!(
                f,
                "governance revision {requested} is outside retained history {earliest}..={current}"
            ),
            Self::InvalidSnapshot(message) => write!(f, "invalid governance snapshot: {message}"),
        }
    }
}

impl std::error::Error for GovernanceError {}

fn valid_rule_deck(rules: WorldRules) -> bool {
    (1..=4096).contains(&rules.max_edit_cells)
        && (1..=4096).contains(&rules.max_fill_cells)
        && (0..=8).contains(&rules.protected_margin)
}
