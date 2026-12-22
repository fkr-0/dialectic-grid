use dg_domain::{
    fnv1a64, BallotChoice, DecisionScope, GovernableKey, GovernableState, GovernableValue,
    Proposal, ProposalStatus, VotingMechanism,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_PROPOSALS: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GovernanceEvent {
    Activated {
        proposal_id: u64,
        scope: DecisionScope,
        key: GovernableKey,
        value: GovernableValue,
        proof: String,
        imported_intent_id: Option<String>,
    },
    RolledBack {
        proposal_id: u64,
        key: GovernableKey,
        value: GovernableValue,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionAnalysis {
    pub eligible: usize,
    pub turnout: usize,
    pub yes: usize,
    pub no: usize,
    pub abstain: usize,
    pub turnout_permille: u16,
    pub passed: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GovernanceBook {
    pub next_id: u64,
    pub proposals: BTreeMap<u64, Proposal>,
}

impl Default for GovernanceBook {
    fn default() -> Self {
        Self {
            next_id: 1,
            proposals: BTreeMap::new(),
        }
    }
}

impl GovernanceBook {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        &mut self,
        realm: &str,
        proposer: &str,
        eligible: BTreeSet<String>,
        epoch: u64,
        scope: DecisionScope,
        mechanism: VotingMechanism,
        key: GovernableKey,
        value: GovernableValue,
        quorum_permille: u16,
        sunset_after: Option<u64>,
        state: &GovernableState,
        imported_intent_id: Option<String>,
    ) -> Result<Proposal, String> {
        if self.proposals.len() >= MAX_PROPOSALS {
            return Err(format!("proposal cap reached ({MAX_PROPOSALS}); compact historical governance records first"));
        }
        if !eligible.contains(proposer) {
            return Err("proposer is not eligible".into());
        }
        if quorum_permille > 1000 {
            return Err("quorum must be 0..=1000 permille".into());
        }
        validate_value(key, &value)?;
        if !matches!(
            mechanism,
            VotingMechanism::SimpleMajority
                | VotingMechanism::QualifiedMajority { .. }
                | VotingMechanism::LiquidDelegated
                | VotingMechanism::Consensus { .. }
        ) {
            return Err("mechanism is schema-supported but not executable for binary world-constant proposals in v1".into());
        }
        let id = self.next_id;
        self.next_id += 1;
        let proposal = Proposal {
            id,
            origin_realm: realm.into(),
            proposer: proposer.into(),
            scope,
            mechanism,
            key,
            value,
            previous_value: current_value(state, key),
            eligible,
            ballots: BTreeMap::new(),
            quorum_permille,
            created_epoch: epoch,
            vote_end_epoch: epoch + 2,
            activation_epoch: None,
            sunset_epoch: sunset_after.map(|n| epoch + 3 + n),
            status: ProposalStatus::Open,
            outcome_proof: None,
            imported_intent_id,
        };
        self.proposals.insert(id, proposal.clone());
        Ok(proposal)
    }

    pub fn vote(
        &mut self,
        proposal_id: u64,
        voter: &str,
        choice: BallotChoice,
    ) -> Result<Proposal, String> {
        let proposal = self
            .proposals
            .get_mut(&proposal_id)
            .ok_or("unknown proposal")?;
        if proposal.status != ProposalStatus::Open {
            return Err("proposal is not open".into());
        }
        if !proposal.eligible.contains(voter) {
            return Err("voter is not eligible".into());
        }
        if proposal.ballots.contains_key(voter) {
            return Err("duplicate ballot".into());
        }
        if let BallotChoice::Delegate(target) = &choice {
            if !proposal.eligible.contains(target) || target == voter {
                return Err("invalid delegation".into());
            }
        }
        proposal.ballots.insert(voter.into(), choice);
        Ok(proposal.clone())
    }

    pub fn tick(&mut self, epoch: u64, state: &mut GovernableState) -> Vec<GovernanceEvent> {
        let mut events = Vec::new();
        let ids: Vec<u64> = self.proposals.keys().copied().collect();
        for id in ids {
            let Some(proposal) = self.proposals.get_mut(&id) else {
                continue;
            };
            if proposal.status == ProposalStatus::Open && epoch >= proposal.vote_end_epoch {
                if passed(proposal) {
                    proposal.status = ProposalStatus::Scheduled;
                    proposal.activation_epoch = Some(epoch + 1);
                    proposal.outcome_proof = Some(outcome_proof(proposal));
                } else {
                    proposal.status = ProposalStatus::Rejected;
                    proposal.outcome_proof = Some(outcome_proof(proposal));
                }
            }
            if proposal.status == ProposalStatus::Scheduled
                && proposal
                    .activation_epoch
                    .is_some_and(|activation| epoch >= activation)
            {
                apply_value(state, proposal.key, &proposal.value);
                proposal.status = ProposalStatus::Active;
                events.push(GovernanceEvent::Activated {
                    proposal_id: proposal.id,
                    scope: proposal.scope,
                    key: proposal.key,
                    value: proposal.value.clone(),
                    proof: proposal.outcome_proof.clone().unwrap_or_default(),
                    imported_intent_id: proposal.imported_intent_id.clone(),
                });
            }
            if proposal.status == ProposalStatus::Active
                && proposal.sunset_epoch.is_some_and(|sunset| epoch >= sunset)
            {
                apply_value(state, proposal.key, &proposal.previous_value);
                proposal.status = ProposalStatus::RolledBack;
                events.push(GovernanceEvent::RolledBack {
                    proposal_id: proposal.id,
                    key: proposal.key,
                    value: proposal.previous_value.clone(),
                });
            }
        }
        events
    }
}

pub fn current_value(state: &GovernableState, key: GovernableKey) -> GovernableValue {
    match key {
        GovernableKey::PublicGateOpen => GovernableValue::Bool(state.public_gate_open),
        GovernableKey::ResourceRate => GovernableValue::U32(state.resource_rate),
        GovernableKey::ArchiveLampPeriod => GovernableValue::U32(state.archive_lamp_period),
    }
}

fn validate_value(key: GovernableKey, value: &GovernableValue) -> Result<(), String> {
    match (key, value) {
        (GovernableKey::PublicGateOpen, GovernableValue::Bool(_)) => Ok(()),
        (GovernableKey::ResourceRate, GovernableValue::U32(v)) if (1..=4).contains(v) => Ok(()),
        (GovernableKey::ArchiveLampPeriod, GovernableValue::U32(v)) if (2..=32).contains(v) => {
            Ok(())
        }
        _ => Err("value outside governable bounds or wrong type".into()),
    }
}

fn apply_value(state: &mut GovernableState, key: GovernableKey, value: &GovernableValue) {
    match (key, value) {
        (GovernableKey::PublicGateOpen, GovernableValue::Bool(v)) => state.public_gate_open = *v,
        (GovernableKey::ResourceRate, GovernableValue::U32(v)) => state.resource_rate = *v,
        (GovernableKey::ArchiveLampPeriod, GovernableValue::U32(v)) => {
            state.archive_lamp_period = *v
        }
        _ => {}
    }
}

fn resolved_choice(proposal: &Proposal, voter: &str, depth: u8) -> BallotChoice {
    if depth > 8 {
        return BallotChoice::Abstain;
    }
    match proposal
        .ballots
        .get(voter)
        .cloned()
        .unwrap_or(BallotChoice::Abstain)
    {
        BallotChoice::Delegate(target) => resolved_choice(proposal, &target, depth + 1),
        other => other,
    }
}

fn passed(proposal: &Proposal) -> bool {
    counterfactual(proposal, proposal.mechanism).passed
}

pub fn counterfactual(proposal: &Proposal, mechanism: VotingMechanism) -> DecisionAnalysis {
    if proposal.eligible.is_empty() {
        return DecisionAnalysis {
            eligible: 0,
            turnout: 0,
            yes: 0,
            no: 0,
            abstain: 0,
            turnout_permille: 0,
            passed: false,
        };
    }
    let turnout = proposal.ballots.len() * 1000 / proposal.eligible.len();
    let mut yes = 0usize;
    let mut no = 0usize;
    let mut abstain = 0usize;
    for voter in &proposal.eligible {
        match resolved_choice(proposal, voter, 0) {
            BallotChoice::Yes => yes += 1,
            BallotChoice::No => no += 1,
            _ => abstain += 1,
        }
    }
    let decisive = yes + no;
    let ratio = if decisive == 0 {
        0
    } else {
        yes * 1000 / decisive
    };
    let mechanism_passed = match mechanism {
        VotingMechanism::SimpleMajority | VotingMechanism::LiquidDelegated => {
            decisive > 0 && ratio > 500
        }
        VotingMechanism::QualifiedMajority { threshold_permille } => {
            decisive > 0 && ratio >= usize::from(threshold_permille)
        }
        VotingMechanism::Consensus { threshold_permille } => {
            decisive > 0 && ratio >= usize::from(threshold_permille.max(900))
        }
        _ => false,
    };
    DecisionAnalysis {
        eligible: proposal.eligible.len(),
        turnout: proposal.ballots.len(),
        yes,
        no,
        abstain,
        turnout_permille: turnout.min(1000) as u16,
        passed: turnout >= usize::from(proposal.quorum_permille) && mechanism_passed,
    }
}

fn outcome_proof(proposal: &Proposal) -> String {
    let canonical = serde_json::to_vec(proposal).unwrap_or_default();
    format!("fnv1a64:{:016x}", fnv1a64(&canonical))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quorum_activation_and_sunset_are_bounded() {
        let mut book = GovernanceBook::default();
        let eligible = ["a".to_string(), "b".to_string()].into_iter().collect();
        let mut state = GovernableState::default();
        let p = book
            .create(
                "r",
                "a",
                eligible,
                0,
                DecisionScope::RealmLocal,
                VotingMechanism::SimpleMajority,
                GovernableKey::PublicGateOpen,
                GovernableValue::Bool(true),
                500,
                Some(2),
                &state,
                None,
            )
            .unwrap();
        book.vote(p.id, "a", BallotChoice::Yes).unwrap();
        book.vote(p.id, "b", BallotChoice::Yes).unwrap();
        assert!(book.tick(2, &mut state).is_empty());
        assert!(!state.public_gate_open);
        assert_eq!(book.tick(3, &mut state).len(), 1);
        assert!(state.public_gate_open);
        assert_eq!(book.tick(5, &mut state).len(), 1);
        assert!(!state.public_gate_open);
    }

    #[test]
    fn unsupported_mechanism_fails_closed() {
        let mut book = GovernanceBook::default();
        let eligible = ["a".to_string()].into_iter().collect();
        assert!(book
            .create(
                "r",
                "a",
                eligible,
                0,
                DecisionScope::RealmLocal,
                VotingMechanism::Quadratic,
                GovernableKey::ResourceRate,
                GovernableValue::U32(2),
                500,
                None,
                &GovernableState::default(),
                None
            )
            .is_err());
    }

    #[test]
    fn eligibility_and_counterfactual_analysis_are_replayable() {
        let mut book = GovernanceBook::default();
        let eligible = ["a".to_string(), "b".to_string(), "c".to_string()]
            .into_iter()
            .collect();
        let state = GovernableState::default();
        let p = book
            .create(
                "r",
                "a",
                eligible,
                0,
                DecisionScope::RealmLocal,
                VotingMechanism::SimpleMajority,
                GovernableKey::ResourceRate,
                GovernableValue::U32(2),
                600,
                None,
                &state,
                None,
            )
            .unwrap();
        assert!(book.vote(p.id, "outsider", BallotChoice::Yes).is_err());
        book.vote(p.id, "a", BallotChoice::Yes).unwrap();
        book.vote(p.id, "b", BallotChoice::Yes).unwrap();
        let p = book.proposals.get(&p.id).unwrap();
        let majority = counterfactual(p, VotingMechanism::SimpleMajority);
        let strict = counterfactual(
            p,
            VotingMechanism::Consensus {
                threshold_permille: 900,
            },
        );
        assert_eq!(majority.turnout_permille, 666);
        assert!(majority.passed);
        assert!(strict.passed);
        assert_eq!(majority, counterfactual(p, VotingMechanism::SimpleMajority));
    }
}
