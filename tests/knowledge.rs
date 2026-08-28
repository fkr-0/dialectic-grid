use dialectic_grid::command::{parse, Command};
use dialectic_grid::{
    curriculum_summary, quest_stage, Game, KnowledgeDomain, KnowledgeTopic, MaterialId, QuestId,
    ReviewSchedule, ReviewScheduleError, StampId, REVIEW_CARD_LIMIT,
};

fn move_to_key_exchange_lab(game: &mut Game) {
    let coord = game
        .world
        .landmarks
        .iter()
        .find(|landmark| landmark.domain == KnowledgeDomain::PublicKeyCrypto)
        .expect("key exchange lab")
        .coord;
    game.player.pos = coord;
}

#[test]
fn crypto_challenge_activation_is_spatially_gated_to_key_exchange_lab() {
    let mut game = Game::starter();
    game.execute(parse("quest rsa").unwrap());
    assert!(game.status.contains("LOCATION LOCK"));
    assert_eq!(game.player.crypto_quests.active(), None);

    game.execute(parse("interact").unwrap());
    assert!(game.status.contains("no learning node in reach"));

    move_to_key_exchange_lab(&mut game);
    game.execute(parse("interact").unwrap());
    assert!(game.status.contains("KEY EXCHANGE LAB"));
    assert!(game.status.contains("synthesis"));

    game.execute(parse("quest rsa").unwrap());
    assert_eq!(
        game.player.crypto_quests.active(),
        Some(QuestId::RsaWorkshop)
    );
    assert!(game.status.contains("RSA Printshop"));
}

#[test]
fn public_key_crypto_is_a_first_class_knowledge_domain_and_world_landmark() {
    assert!(KnowledgeDomain::ALL.contains(&KnowledgeDomain::PublicKeyCrypto));
    assert_eq!(
        KnowledgeDomain::PublicKeyCrypto.label(),
        "public-key cryptography"
    );

    let game = Game::starter();
    let landmark = game
        .world
        .landmarks
        .iter()
        .find(|landmark| landmark.domain == KnowledgeDomain::PublicKeyCrypto)
        .expect("starter world should expose the public-key crypto district focus");
    assert_eq!(landmark.glyph, 'K');
    assert_eq!(landmark.name, "Key Exchange Lab");
}

#[test]
fn rsa_and_elgamal_are_selectable_player_focus_topics() {
    let mut game = Game::starter();
    assert_eq!(
        game.player.topic_focus,
        KnowledgeTopic::PublicKeyCryptography
    );

    game.execute(parse("focus rsa").unwrap());
    assert_eq!(game.player.topic_focus, KnowledgeTopic::Rsa);
    assert!(game.status.contains("RSA"));
    assert!(game.status.contains("modular arithmetic"));

    game.execute(Command::Focus(KnowledgeTopic::ElGamal));
    assert_eq!(game.player.topic_focus, KnowledgeTopic::ElGamal);
    assert!(game.status.contains("ephemeral randomness"));
}

#[test]
fn curriculum_covers_public_key_reasoning_not_attack_tooling() {
    let summary = curriculum_summary();
    for concept in [
        "modular arithmetic",
        "primes",
        "groups",
        "inverses",
        "exponentiation",
        "signatures",
        "fingerprints",
        "trust",
        "authenticated exchange",
        "forward-secrecy",
        "hybrid encryption",
    ] {
        assert!(
            summary.contains(concept),
            "missing curriculum concept {concept}"
        );
    }

    let mut game = Game::starter();
    game.execute(Command::Topics);
    assert!(game.status.contains("public-key-crypto"));
    assert!(game.status.contains("rsa"));
    assert!(game.status.contains("elgamal"));
    assert!(game.status.contains("institutional-reasoning"));
}

#[test]
fn institutional_reasoning_scores_defensible_concepts_without_requiring_philosopher_names() {
    let stage = quest_stage(QuestId::InstitutionalReasoning, 0).unwrap();
    assert_eq!(
        stage.score(
            "authenticated provenance binds identity, but legitimacy and entitlement are separate questions"
        ),
        100
    );
    assert_eq!(
        stage.score("authenticated identity is not automatically legitimate"),
        75
    );
    assert_eq!(
        stage.score("Schmitt Marx Sartre Camus Rand"),
        0,
        "philosopher-name recall is not the scoring authority"
    );

    for index in 0..4 {
        let stage = quest_stage(QuestId::InstitutionalReasoning, index).unwrap();
        assert!(stage.prompt.contains("INSTITUTIONAL REASONING"));
        assert!(!stage.synthesis.is_empty());
    }
    assert_eq!(REVIEW_CARD_LIMIT, 16);
}

#[test]
fn rsa_quest_is_multistage_deterministic_and_rewards_progression() {
    let mut first = Game::starter();
    let mut second = Game::starter();

    for game in [&mut first, &mut second] {
        move_to_key_exchange_lab(game);
        for command in [
            "quest rsa",
            "answer 55 40 27 confidence=90",
            "answer public encrypt private decrypt sign verify confidence=80",
            "answer textbook RSA needs random padding like OAEP confidence=85",
            "answer graffiti coding signature fingerprint trust hybrid confidence=95",
        ] {
            game.execute(parse(command).unwrap());
        }
    }

    let progress = first.player.crypto_quests.progress(QuestId::RsaWorkshop);
    assert!(progress.completed());
    assert_eq!(progress.stage(), 4);
    assert_eq!(first.player.xp, 400);
    assert_eq!(first.player.reputation, 5);
    assert_eq!(first.player.resources.insight, 20);
    assert_eq!(first.player.resources.cipher_parts, 4);
    assert_eq!(first.player.resources.trust_marks, 1);
    assert_eq!(
        first
            .player
            .knowledge
            .level(KnowledgeDomain::PublicKeyCrypto),
        3
    );
    assert_eq!(
        first
            .player
            .knowledge
            .mastery_basis_points(KnowledgeDomain::PublicKeyCrypto),
        10_000
    );
    assert_eq!(first.learning_events, second.learning_events);
    assert_eq!(first.review_schedule, second.review_schedule);
    assert_eq!(first.learning_events.len(), 4);
    assert!(first.learning_events.last().unwrap().quest_completed);
    assert!(first.status.contains("QUEST CLEAR"));
}

#[test]
fn elgamal_quest_uses_toy_group_math_and_teaches_nonce_and_forward_secrecy() {
    let mut game = Game::starter();
    move_to_key_exchange_lab(&mut game);
    for command in [
        "quest elgamal",
        "answer 8 confidence=70",
        "answer 10 14 confidence=75",
        "answer fresh ephemeral random reuse confidence=80",
        "answer authenticate identity ephemeral forward secrecy hybrid confidence=90",
    ] {
        game.execute(parse(command).unwrap());
    }

    assert!(game
        .player
        .crypto_quests
        .progress(QuestId::ElGamalRelay)
        .completed());
    assert_eq!(game.learning_events.len(), 4);
    assert!(game.status.contains("QUEST CLEAR"));
    assert!(game.player.resources.trust_marks >= 1);
}

#[test]
fn partial_credit_and_confidence_update_semantic_learning_delta() {
    let mut game = Game::starter();
    move_to_key_exchange_lab(&mut game);
    game.execute(parse("quest rsa").unwrap());
    game.execute(parse("answer 55 40 9 confidence=82").unwrap());

    let event = game.learning_events.last().unwrap();
    assert_eq!(event.score, 66);
    assert_eq!(event.confidence, 82);
    assert_eq!(event.mastery_before, 0);
    assert_eq!(event.mastery_after, 1_650);
    assert_eq!(event.xp_delta, 66);
    assert!(event.advanced);
    assert!(!event.quest_completed);
    assert_eq!(
        game.player
            .knowledge
            .confidence_basis_points(KnowledgeDomain::PublicKeyCrypto),
        8_200
    );
    assert!(game.status.contains("STAGE PASS"));
}

#[test]
fn crypto_mastery_unlocks_cipher_glass_and_completed_quest_enables_trust_sigil() {
    let mut game = Game::starter();
    game.execute(parse("mat cipher-glass").unwrap());
    assert!(game.status.contains("KNOWLEDGE LOCK"));
    move_to_key_exchange_lab(&mut game);

    for command in [
        "quest rsa",
        "answer 55 40 27 confidence=90",
        "answer public encrypt private decrypt sign verify confidence=90",
    ] {
        game.execute(parse(command).unwrap());
    }
    assert_eq!(
        game.player
            .knowledge
            .level(KnowledgeDomain::PublicKeyCrypto),
        1
    );
    game.execute(parse("mat cipher-glass").unwrap());
    assert_eq!(game.selected_material, MaterialId::CipherGlass);

    for command in [
        "answer textbook RSA random padding OAEP confidence=90",
        "answer graffiti coding signature fingerprint trust hybrid confidence=90",
        "build on",
    ] {
        game.execute(parse(command).unwrap());
    }
    assert_eq!(game.player.resources.trust_marks, 1);
    game.execute(Command::Stamp(
        StampId::TrustSigil,
        dialectic_grid::Coord::new(5, 10),
    ));
    assert_eq!(game.player.resources.trust_marks, 0);
    assert_eq!(
        game.world.tile(dialectic_grid::Coord::new(6, 10)),
        Some(MaterialId::CipherGlass)
    );
    assert!(game.status.contains("signed-wall provenance"));
}

#[test]
fn public_key_synthesis_node_reinforces_identity_exchange_and_hybrid_distinctions() {
    let mut game = Game::starter();
    move_to_key_exchange_lab(&mut game);
    for command in [
        "quest synthesis",
        "answer signature fingerprint key distribution trust confidence=85",
        "answer authenticate identity exchange encryption confidence=85",
        "answer ephemeral session forward secrecy long-term confidence=90",
        "answer asymmetric symmetric bulk authenticated trust key distribution confidence=95",
    ] {
        game.execute(parse(command).unwrap());
    }

    assert!(game
        .player
        .crypto_quests
        .progress(QuestId::PublicKeySynthesis)
        .completed());
    assert_eq!(game.learning_events.len(), 4);
    assert!(game.status.contains("QUEST CLEAR"));
    assert_eq!(game.learning_events[0].quest, QuestId::PublicKeySynthesis);
}

#[test]
fn review_schedule_is_bounded_deterministic_and_replayable_from_learning_events() {
    let mut game = Game::starter();
    move_to_key_exchange_lab(&mut game);
    for command in [
        "quest rsa",
        "answer 55 40 27 confidence=90",
        "answer public encrypt private decrypt sign verify confidence=80",
        "answer textbook RSA random padding OAEP confidence=85",
        "answer graffiti coding signature fingerprint trust hybrid confidence=95",
    ] {
        game.execute(parse(command).unwrap());
    }

    assert!(game.review_schedule.len() <= REVIEW_CARD_LIMIT);
    let replayed = ReviewSchedule::replay(&game.learning_events).unwrap();
    assert_eq!(replayed, game.review_schedule);
    assert_eq!(replayed.last_event_sequence(), 4);
    let cards: Vec<_> = replayed.cards().copied().collect();
    assert_eq!(cards.len(), 4);
    assert!(cards.iter().all(|card| card.interval_events >= 1));

    let mut duplicate = replayed.clone();
    assert!(matches!(
        duplicate.apply_learning_event(game.learning_events.last().unwrap()),
        Err(ReviewScheduleError::NonMonotonicEvent { .. })
    ));

    let schedule_before_render = game.review_schedule.clone();
    let events_before_render = game.learning_events.clone();
    let _frame = dialectic_grid::render::render(&game, false);
    assert_eq!(game.review_schedule, schedule_before_render);
    assert_eq!(game.learning_events, events_before_render);

    game.execute(parse("review").unwrap());
    assert!(game.status.contains("REVIEW SCHEDULE"));
    assert!(game.status.contains("cards=4"));
}
