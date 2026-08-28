use dialectic_grid::knowledge::{LearningEvent, QuestId};
use dialectic_grid::{
    EvidenceSource, Game, KnowledgeDomain, MasteryGraph, MasteryGraphError, MasteryNodeDef,
    MasteryNodeId, MasteryPrerequisite, MasteryReplayError, MasteryState,
    CODING_REPRODUCIBLE_BUILDS, INSTITUTIONAL_REASONED_AUTHORITY, MAX_MASTERY_NODES,
    PKC_AUTHENTICATED_EXCHANGE, PKC_IDENTITY_TRUST, RAP_CONTEXT_AND_CITATION,
    SYNTH_CONTEXTUAL_TRUST, SYNTH_VERIFIABLE_PUBLICATION, URBAN_PROVENANCE_MARK,
};

fn learning(sequence: u64, stage: u8, score: u8, before: u16, after: u16) -> LearningEvent {
    LearningEvent {
        event_sequence: sequence,
        quest: QuestId::PublicKeySynthesis,
        stage_index: stage,
        score,
        confidence: 80,
        mastery_before: before,
        mastery_after: after,
        xp_delta: u32::from(score),
        insight_delta: u32::from(score) / 20,
        cipher_parts_delta: 1,
        trust_marks_delta: 0,
        reputation_delta: 0,
        advanced: score >= 60,
        quest_completed: false,
    }
}

fn base(id: u16, key: &'static str) -> MasteryNodeDef {
    MasteryNodeDef {
        id: MasteryNodeId(id),
        key,
        label: key,
        domain: Some(KnowledgeDomain::Coding),
        source: EvidenceSource::DomainMastery(KnowledgeDomain::Coding),
        mastery_threshold: 1,
        prerequisites: vec![],
    }
}

#[test]
fn canonical_graph_is_cross_domain_bounded_and_topologically_deterministic() {
    let first = MasteryGraph::canonical().unwrap();
    let second = MasteryGraph::canonical().unwrap();
    assert_eq!(first, second);
    assert_eq!(first.len(), 8);
    assert!(first.len() <= MAX_MASTERY_NODES);
    assert_eq!(first.edge_count(), 7);

    let domains: Vec<_> = first.nodes().filter_map(|node| node.domain).collect();
    assert!(domains.contains(&KnowledgeDomain::PublicKeyCrypto));
    assert!(domains.contains(&KnowledgeDomain::Coding));
    assert!(domains.contains(&KnowledgeDomain::UrbanArt));
    assert!(domains.contains(&KnowledgeDomain::NinetiesRap));
    assert!(domains.contains(&KnowledgeDomain::Absurdism));
    assert!(
        domains
            .iter()
            .map(|domain| *domain as usize)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            >= 4
    );

    let order = first.canonical_order();
    for synthesis in [SYNTH_VERIFIABLE_PUBLICATION, SYNTH_CONTEXTUAL_TRUST] {
        let synthesis_position = order.iter().position(|id| *id == synthesis).unwrap();
        for prerequisite in &first.node(synthesis).unwrap().prerequisites {
            assert!(
                order
                    .iter()
                    .position(|id| *id == prerequisite.node)
                    .unwrap()
                    < synthesis_position
            );
        }
    }
    let institutional_position = order
        .iter()
        .position(|id| *id == INSTITUTIONAL_REASONED_AUTHORITY)
        .unwrap();
    for prerequisite in &first
        .node(INSTITUTIONAL_REASONED_AUTHORITY)
        .unwrap()
        .prerequisites
    {
        assert!(
            order
                .iter()
                .position(|id| *id == prerequisite.node)
                .unwrap()
                < institutional_position
        );
    }
}

#[test]
fn validation_rejects_duplicate_missing_self_cycle_threshold_and_capacity() {
    let duplicate = vec![base(1, "a"), base(1, "b")];
    assert!(matches!(
        MasteryGraph::new(duplicate),
        Err(MasteryGraphError::DuplicateId(MasteryNodeId(1)))
    ));

    let mut missing = base(2, "missing");
    missing.prerequisites = vec![MasteryPrerequisite::new(MasteryNodeId(99), 1)];
    assert!(matches!(
        MasteryGraph::new(vec![base(1, "a"), missing]),
        Err(MasteryGraphError::MissingReference { .. })
    ));

    let mut self_edge = base(1, "self");
    self_edge.prerequisites = vec![MasteryPrerequisite::new(MasteryNodeId(1), 1)];
    assert!(matches!(
        MasteryGraph::new(vec![self_edge]),
        Err(MasteryGraphError::SelfEdge(MasteryNodeId(1)))
    ));

    let mut a = base(1, "a");
    a.prerequisites = vec![MasteryPrerequisite::new(MasteryNodeId(2), 1)];
    let mut b = base(2, "b");
    b.prerequisites = vec![MasteryPrerequisite::new(MasteryNodeId(1), 1)];
    assert_eq!(MasteryGraph::new(vec![a, b]), Err(MasteryGraphError::Cycle));

    let mut invalid = base(1, "invalid");
    invalid.mastery_threshold = 10_001;
    assert!(matches!(
        MasteryGraph::new(vec![invalid]),
        Err(MasteryGraphError::InvalidThreshold { .. })
    ));

    let over_capacity = (0..=MAX_MASTERY_NODES)
        .map(|index| base(index as u16 + 1, "capacity"))
        .collect();
    assert!(matches!(
        MasteryGraph::new(over_capacity),
        Err(MasteryGraphError::NodeCapacity { .. })
    ));
}

#[test]
fn starter_domain_evidence_and_pkc_learning_unlock_multi_domain_synthesis() {
    let graph = MasteryGraph::canonical().unwrap();
    let game = Game::starter();
    assert_eq!(
        game.mastery
            .progress(CODING_REPRODUCIBLE_BUILDS)
            .unwrap()
            .evidence_basis_points,
        3_500
    );
    assert_eq!(
        game.mastery
            .progress(URBAN_PROVENANCE_MARK)
            .unwrap()
            .evidence_basis_points,
        3_500
    );
    assert_eq!(
        game.mastery
            .progress(RAP_CONTEXT_AND_CITATION)
            .unwrap()
            .evidence_basis_points,
        3_500
    );
    assert_eq!(
        game.mastery
            .progress(PKC_IDENTITY_TRUST)
            .unwrap()
            .evidence_basis_points,
        0
    );
    assert_eq!(
        game.mastery
            .missing_prerequisites(&graph, SYNTH_VERIFIABLE_PUBLICATION),
        vec![PKC_IDENTITY_TRUST]
    );

    let events = [
        learning(1, 0, 100, 0, 2_500),
        learning(2, 1, 100, 2_500, 5_000),
    ];
    let replayed = MasteryState::replay(
        &graph,
        |domain| game.player.knowledge.mastery_basis_points(domain),
        &events,
    )
    .unwrap();
    assert!(replayed.prerequisites_satisfied(&graph, SYNTH_VERIFIABLE_PUBLICATION));
    assert!(replayed.prerequisites_satisfied(&graph, SYNTH_CONTEXTUAL_TRUST));
    assert!(!replayed.node_mastered(&graph, SYNTH_VERIFIABLE_PUBLICATION));
    assert!(!replayed.node_mastered(&graph, SYNTH_CONTEXTUAL_TRUST));
    assert!(replayed.node_mastered(&graph, PKC_IDENTITY_TRUST));
    assert!(replayed.node_mastered(&graph, PKC_AUTHENTICATED_EXCHANGE));
}

#[test]
fn mastery_learning_projection_replay_is_exact_and_rejects_duplicate_or_gap_atomically() {
    let graph = MasteryGraph::canonical().unwrap();
    let game = Game::starter();
    let genesis = |domain| game.player.knowledge.mastery_basis_points(domain);
    let events = vec![
        learning(1, 0, 66, 0, 1_650),
        learning(2, 1, 80, 1_650, 3_650),
    ];
    let replayed = MasteryState::replay(&graph, genesis, &events).unwrap();
    let mut incremental = MasteryState::genesis(&graph, genesis);
    for event in &events {
        incremental.apply_learning_event(&graph, event).unwrap();
    }
    assert_eq!(replayed, incremental);
    assert_eq!(replayed.last_learning_event_sequence(), 2);
    assert!(
        replayed
            .progress(PKC_IDENTITY_TRUST)
            .unwrap()
            .review_due_event_sequence
            > 1
    );

    let before = incremental.clone();
    assert_eq!(
        incremental.apply_learning_event(&graph, &events[1]),
        Err(MasteryReplayError::LearningSequence {
            expected: 3,
            incoming: 2
        })
    );
    assert_eq!(incremental, before);

    let gap = learning(4, 0, 100, 3_650, 6_150);
    assert_eq!(
        incremental.apply_learning_event(&graph, &gap),
        Err(MasteryReplayError::LearningSequence {
            expected: 3,
            incoming: 4
        })
    );
    assert_eq!(incremental, before);
}
