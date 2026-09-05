use dialectic_grid::command::parse;
use dialectic_grid::{
    GovernanceError, GovernanceState, ProposalId, ProposalStatus, RuleChange, VoteChoice,
    VotingRule, World,
};

#[test]
fn player_votes_change_a_real_world_constant_and_subsequent_2d_build_behavior() {
    let mut game = dialectic_grid::Game::starter();

    for command in [
        "propose max-edit 4",
        "vote 1 yes",
        "resolve 1",
        "build on",
        "mat brick",
        "line 3 6 8 6",
    ] {
        game.execute(parse(command).unwrap());
    }

    assert_eq!(game.world.rules.max_edit_cells, 4);
    assert_eq!(game.governance.revision(), 1);
    assert_eq!(game.world.revision(), 0);
    assert!(game.status.contains("rule limit is 4"));

    for command in [
        "propose max-edit 8",
        "vote 2 yes",
        "resolve 2",
        "line 3 6 8 6",
    ] {
        game.execute(parse(command).unwrap());
    }

    assert_eq!(game.world.rules.max_edit_cells, 8);
    assert_eq!(game.governance.revision(), 2);
    assert_eq!(game.world.revision(), 1);
    assert_eq!(game.events[0].governance_revision, Some(2));
    assert!(game.status.contains("WORLD DELTA"));
}

#[test]
fn historical_rule_decks_are_reconstructed_from_accepted_and_rejected_events() {
    let mut governance = GovernanceState::starter();
    let mut rules = World::starter().rules;

    let first = governance
        .propose(
            "local-player",
            RuleChange::MaxEditCells(12),
            VotingRule::default_local(),
        )
        .unwrap();
    governance
        .vote(first, "local-player", VoteChoice::Yes)
        .unwrap();
    governance.resolve(first, &mut rules).unwrap();

    let second = governance
        .propose(
            "local-player",
            RuleChange::PublicBuild(false),
            VotingRule::default_local(),
        )
        .unwrap();
    governance
        .vote(second, "local-player", VoteChoice::No)
        .unwrap();
    governance.resolve(second, &mut rules).unwrap();

    let third = governance
        .propose(
            "local-player",
            RuleChange::MaxEditCells(4),
            VotingRule::default_local(),
        )
        .unwrap();
    governance
        .vote(third, "local-player", VoteChoice::Yes)
        .unwrap();
    governance.resolve(third, &mut rules).unwrap();

    assert_eq!(governance.rules_at_revision(0).unwrap().max_edit_cells, 256);
    assert_eq!(governance.rules_at_revision(1).unwrap().max_edit_cells, 12);
    assert!(governance.rules_at_revision(2).unwrap().public_build);
    assert_eq!(governance.rules_at_revision(3).unwrap().max_edit_cells, 4);
    assert_eq!(governance.rules_at_revision(3).unwrap(), rules);
    assert!(matches!(
        governance.rules_at_revision(4),
        Err(GovernanceError::HistoricalRevisionUnavailable { .. })
    ));
}

#[test]
fn multi_player_majority_is_deterministic_and_result_event_replays() {
    let mut world = World::starter();
    let mut governance = GovernanceState::new(["alice", "bob", "cy"]);
    let id = governance
        .propose(
            "alice",
            RuleChange::PublicBuild(false),
            VotingRule::SimpleMajority { quorum: 2 },
        )
        .unwrap();

    governance.vote(id, "alice", VoteChoice::Yes).unwrap();
    governance.vote(id, "bob", VoteChoice::No).unwrap();
    governance.vote(id, "cy", VoteChoice::Yes).unwrap();
    let event = governance.resolve(id, &mut world.rules).unwrap();

    assert!(event.accepted);
    assert_eq!(event.tally.yes, 2);
    assert_eq!(event.tally.no, 1);
    assert!(!world.rules.public_build);
    assert_eq!(
        governance.proposal(id).unwrap().status,
        ProposalStatus::Accepted
    );

    let mut replica_rules = World::starter().rules;
    let mut replica_governance = GovernanceState::new(["alice", "bob", "cy"]);
    replica_governance
        .apply_event(&event, &mut replica_rules)
        .unwrap();
    assert_eq!(replica_rules, world.rules);
    assert_eq!(replica_governance.revision(), governance.revision());
}

#[test]
fn quorum_tie_duplicate_and_ineligible_votes_fail_closed() {
    let mut rules = World::starter().rules;
    let mut governance = GovernanceState::new(["alice", "bob", "cy"]);
    let id = governance
        .propose(
            "alice",
            RuleChange::MaxFillCells(64),
            VotingRule::SimpleMajority { quorum: 2 },
        )
        .unwrap();

    governance.vote(id, "alice", VoteChoice::Yes).unwrap();
    assert_eq!(
        governance.vote(id, "alice", VoteChoice::No),
        Err(GovernanceError::DuplicateVote("alice".into()))
    );
    assert_eq!(
        governance.vote(id, "outsider", VoteChoice::Yes),
        Err(GovernanceError::IneligibleVoter("outsider".into()))
    );
    assert_eq!(
        governance.resolve(id, &mut rules),
        Err(GovernanceError::QuorumNotMet { have: 1, need: 2 })
    );

    governance.vote(id, "bob", VoteChoice::No).unwrap();
    let event = governance.resolve(id, &mut rules).unwrap();
    assert!(!event.accepted);
    assert_eq!(rules.max_fill_cells, 128);
    assert_eq!(
        governance.proposal(id).unwrap().status,
        ProposalStatus::Rejected
    );
}

#[test]
fn bounded_rule_values_and_voting_rules_cannot_be_bypassed() {
    let mut governance = GovernanceState::new(["alice", "bob"]);

    assert!(matches!(
        governance.propose(
            "alice",
            RuleChange::MaxEditCells(0),
            VotingRule::SimpleMajority { quorum: 1 }
        ),
        Err(GovernanceError::InvalidRuleValue(_))
    ));
    assert!(matches!(
        governance.propose(
            "alice",
            RuleChange::ProtectedMargin(99),
            VotingRule::SimpleMajority { quorum: 1 }
        ),
        Err(GovernanceError::InvalidRuleValue(_))
    ));
    assert_eq!(
        governance.propose(
            "alice",
            RuleChange::MaxEditCells(12),
            VotingRule::SimpleMajority { quorum: 3 }
        ),
        Err(GovernanceError::InvalidVotingRule)
    );
    assert_eq!(
        governance.propose(
            "outsider",
            RuleChange::MaxEditCells(12),
            VotingRule::SimpleMajority { quorum: 1 }
        ),
        Err(GovernanceError::IneligibleVoter("outsider".into()))
    );
}

#[test]
fn replay_rejects_wrong_governance_revision() {
    let mut source_rules = World::starter().rules;
    let mut source = GovernanceState::new(["alice"]);
    let id = source
        .propose(
            "alice",
            RuleChange::ProtectedMargin(2),
            VotingRule::default_local(),
        )
        .unwrap();
    source.vote(id, "alice", VoteChoice::Yes).unwrap();
    let event = source.resolve(id, &mut source_rules).unwrap();

    let mut replica = GovernanceState::new(["alice"]);
    let mut replica_rules = World::starter().rules;
    replica.apply_event(&event, &mut replica_rules).unwrap();

    assert!(matches!(
        replica.apply_event(&event, &mut replica_rules),
        Err(GovernanceError::RevisionMismatch { .. })
    ));
    assert_eq!(replica.proposal(ProposalId(1)), None);
}
