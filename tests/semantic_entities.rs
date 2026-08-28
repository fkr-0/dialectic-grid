use dialectic_grid::command::{parse, Command};
use dialectic_grid::interaction::{
    entity_definition, InteractionError, InteractionState, SemanticEntityId, SemanticEntityState,
    MAX_INTERACTION_EVENTS, SEMANTIC_ENTITIES,
};
use dialectic_grid::mastery::{MasteryGraph, SYNTH_CONTEXTUAL_TRUST, SYNTH_VERIFIABLE_PUBLICATION};
use dialectic_grid::render::{render_with_options, RenderOptions};
use dialectic_grid::{Game, KnowledgeDomain, QuestId};

fn move_to_key_exchange_lab(game: &mut Game) {
    game.player.pos = game
        .world
        .landmarks
        .iter()
        .find(|landmark| landmark.domain == KnowledgeDomain::PublicKeyCrypto)
        .unwrap()
        .coord;
}

fn complete_public_key_synthesis(game: &mut Game) {
    move_to_key_exchange_lab(game);
    for command in [
        "quest synthesis",
        "answer signature fingerprint key distribution trust confidence=90",
        "answer authenticate identity exchange encryption confidence=90",
        "answer ephemeral session forward secrecy long-term confidence=90",
        "answer asymmetric symmetric bulk authenticated trust key distribution confidence=90",
    ] {
        game.execute(parse(command).unwrap());
    }
    assert!(game
        .player
        .crypto_quests
        .progress(QuestId::PublicKeySynthesis)
        .completed());
}

#[test]
fn semantic_entity_definitions_are_small_stable_and_spatially_anchored() {
    assert_eq!(SEMANTIC_ENTITIES.len(), 2);
    assert!(SEMANTIC_ENTITIES.len() <= dialectic_grid::MAX_SEMANTIC_ENTITIES);
    assert_eq!(
        entity_definition(SemanticEntityId::SwitchboardKeeper).coord,
        dialectic_grid::Coord::new(35, 16)
    );
    assert_eq!(
        entity_definition(SemanticEntityId::ProvenanceRelay).coord,
        dialectic_grid::Coord::new(18, 10)
    );
    assert_eq!(
        SemanticEntityId::SwitchboardKeeper.key(),
        "keeper.switchboard"
    );
    assert_eq!(
        SemanticEntityId::ProvenanceRelay.key(),
        "console.provenance-relay"
    );
}

#[test]
fn wrong_location_and_missing_graph_prerequisites_fail_closed_without_mutation() {
    let mut game = Game::starter();
    let before = game.clone();
    game.execute(parse("use keeper.switchboard").unwrap());
    assert!(game.status.contains("LOCATION LOCK"));
    assert_eq!(game.player, before.player);
    assert_eq!(game.mastery, before.mastery);
    assert_eq!(game.interactions, before.interactions);
    assert!(game.interaction_events.is_empty());

    game.player.pos = entity_definition(SemanticEntityId::SwitchboardKeeper).coord;
    let before_mastery = game.mastery.clone();
    let before_interactions = game.interactions.clone();
    game.execute(parse("use keeper.switchboard").unwrap());
    assert!(game.status.contains("GRAPH LOCK"));
    assert!(game.status.contains("pkc.identity-trust"));
    assert_eq!(game.mastery, before_mastery);
    assert_eq!(game.interactions, before_interactions);
    assert!(game.interaction_events.is_empty());
}

#[test]
fn supported_learning_then_npc_and_relay_sequence_completes_syntheses_and_consumes_one_mark() {
    let mut game = Game::starter();
    complete_public_key_synthesis(&mut game);
    let graph = MasteryGraph::canonical().unwrap();

    // Existing public-key quest authority remains unchanged before entity use.
    assert_eq!(game.player.xp, 400);
    assert_eq!(game.player.reputation, 5);
    assert_eq!(game.player.resources.insight, 20);
    assert_eq!(game.player.resources.cipher_parts, 4);
    assert_eq!(game.player.resources.trust_marks, 1);
    assert_eq!(game.learning_events.len(), 4);
    assert!(game
        .mastery
        .prerequisites_satisfied(&graph, SYNTH_VERIFIABLE_PUBLICATION));
    assert!(game
        .mastery
        .prerequisites_satisfied(&graph, SYNTH_CONTEXTUAL_TRUST));
    assert!(!game
        .mastery
        .node_mastered(&graph, SYNTH_VERIFIABLE_PUBLICATION));

    game.player.pos = entity_definition(SemanticEntityId::SwitchboardKeeper).coord;
    game.execute(Command::Nearby);
    assert!(game.status.contains("keeper.switchboard:waiting:ready"));
    game.execute(parse("use keeper.switchboard").unwrap());
    assert_eq!(
        game.interactions
            .entity_state(SemanticEntityId::SwitchboardKeeper),
        Some(SemanticEntityState::KeeperAuthorized)
    );
    assert!(game
        .mastery
        .node_mastered(&graph, SYNTH_VERIFIABLE_PUBLICATION));
    assert_eq!(game.player.resources.trust_marks, 1);

    game.player.pos = entity_definition(SemanticEntityId::ProvenanceRelay).coord;
    game.execute(parse("use console.provenance-relay").unwrap());
    assert_eq!(
        game.interactions
            .entity_state(SemanticEntityId::ProvenanceRelay),
        Some(SemanticEntityState::RelayPrepared)
    );
    assert_eq!(game.player.resources.trust_marks, 1);
    game.execute(parse("use console.provenance-relay").unwrap());
    assert_eq!(
        game.interactions
            .entity_state(SemanticEntityId::ProvenanceRelay),
        Some(SemanticEntityState::RelayAttested)
    );
    assert!(game.mastery.node_mastered(&graph, SYNTH_CONTEXTUAL_TRUST));
    assert_eq!(game.player.resources.trust_marks, 0);
    assert_eq!(game.interaction_events.len(), 3);
    assert!(game.interaction_events.len() <= MAX_INTERACTION_EVENTS);
    assert_eq!(
        game.interaction_events
            .iter()
            .map(|event| event.event_sequence)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    assert!(!game.status.contains("RelayPrepared"));
    assert!(game.status.contains("attested"));
}

#[test]
fn interaction_event_replay_is_exact_and_duplicate_gap_stale_before_fail_atomically() {
    let mut source = Game::starter();
    complete_public_key_synthesis(&mut source);
    let graph = MasteryGraph::canonical().unwrap();
    let initial_mastery = source.mastery.clone();
    let initial_trust = source.player.resources.trust_marks;

    source.player.pos = entity_definition(SemanticEntityId::SwitchboardKeeper).coord;
    source.execute(parse("use keeper.switchboard").unwrap());
    source.player.pos = entity_definition(SemanticEntityId::ProvenanceRelay).coord;
    source.execute(parse("use console.provenance-relay").unwrap());
    source.execute(parse("use console.provenance-relay").unwrap());

    let replayed = InteractionState::replay(
        &graph,
        initial_mastery,
        initial_trust,
        &source.interaction_events,
    )
    .unwrap();
    assert_eq!(replayed.state, source.interactions);
    assert_eq!(replayed.mastery, source.mastery);
    assert_eq!(replayed.trust_marks, source.player.resources.trust_marks);

    let mut state = InteractionState::starter();
    // Reset the two synthesis completions by rebuilding mastery from the four learning events.
    let mut mastery = dialectic_grid::MasteryState::replay(
        &graph,
        |domain| {
            Game::starter()
                .player
                .knowledge
                .mastery_basis_points(domain)
        },
        &source.learning_events,
    )
    .unwrap();
    let mut trust = initial_trust;
    let first = source.interaction_events[0].clone();
    state
        .apply_event(&graph, &mut mastery, &mut trust, &first)
        .unwrap();
    let after_first = (state.clone(), mastery.clone(), trust);

    assert!(matches!(
        state.apply_event(&graph, &mut mastery, &mut trust, &first),
        Err(InteractionError::Sequence { .. })
    ));
    assert_eq!((state.clone(), mastery.clone(), trust), after_first);

    let mut gap = source.interaction_events[1].clone();
    gap.event_sequence = 3;
    assert!(matches!(
        state.apply_event(&graph, &mut mastery, &mut trust, &gap),
        Err(InteractionError::Sequence { .. })
    ));
    assert_eq!((state.clone(), mastery.clone(), trust), after_first);

    let mut stale = source.interaction_events[1].clone();
    stale.prior_state = SemanticEntityState::RelayPrepared;
    assert!(matches!(
        state.apply_event(&graph, &mut mastery, &mut trust, &stale),
        Err(InteractionError::StalePrecondition { .. })
    ));
    assert_eq!((state, mastery, trust), after_first);
}

#[test]
fn mastery_and_entity_state_are_renderer_independent() {
    let mut game = Game::starter();
    complete_public_key_synthesis(&mut game);
    game.player.pos = entity_definition(SemanticEntityId::SwitchboardKeeper).coord;
    game.execute(parse("use keeper.switchboard").unwrap());
    let before = game.clone();
    let _ = render_with_options(&game, RenderOptions::new(80, 24, false));
    assert_eq!(game, before);
}
