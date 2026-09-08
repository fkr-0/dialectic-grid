use dialectic_grid::command::{parse, Command};
use dialectic_grid::{AmbientPhase, Coord, Game, SessionRole};

#[test]
fn archive_discovery_is_first_visit_only_and_rewards_exploration() {
    let mut game = Game::starter();
    game.player.pos = Coord::new(4, 4);
    let xp_before = game.player.xp;
    let insight_before = game.player.resources.insight;

    game.execute(Command::Move(0, -1));
    assert!(game.status.contains("ARCHIVE FIND: Absurdist Steps"));
    assert_eq!(game.exploration.discovered_sites(), 1);
    assert_eq!(game.player.xp, xp_before);
    assert_eq!(game.player.resources.insight, insight_before);

    game.execute(Command::Move(0, 1));
    game.execute(Command::Move(0, -1));
    assert_eq!(game.exploration.discovered_sites(), 1);
    assert_eq!(game.player.xp, xp_before);
}

#[test]
fn prime_cypher_session_is_recurring_but_once_per_cycle() {
    let mut game = Game::starter();
    game.player.pos = Coord::new(28, 9);
    game.execute(Command::Visit);
    assert!(game.status.contains("opens only during prime-cypher"));

    while game.exploration.phase() != AmbientPhase::PrimeCypher {
        game.player.pos = Coord::new(20, 9);
        game.execute(Command::Move(1, 0));
        game.execute(Command::Move(-1, 0));
    }
    game.player.pos = Coord::new(28, 9);
    let xp_before = game.player.xp;
    game.execute(Command::Visit);
    assert!(game.status.contains("CYPHER SESSION"));
    assert_eq!(game.player.xp, xp_before);
    assert_eq!(game.exploration.cypher_tokens(), 1);
    game.execute(Command::Visit);
    assert!(game.status.contains("already claimed"));
}

#[test]
fn observer_can_roam_but_cannot_mutate_world_learning_or_governance() {
    let mut game = Game::starter_session("spectator-7", SessionRole::Observer).unwrap();
    let world_revision = game.world.revision();
    let governance_revision = game.governance.revision();
    let tick = game.exploration.tick();

    game.execute(Command::Move(1, 0));
    assert_eq!(game.player.pos, Coord::new(5, 4));
    assert_eq!(game.exploration.tick(), tick);

    game.execute(Command::Builder(Some(true)));
    assert!(game.status.contains("OBSERVER LOCK"));
    game.execute(parse("propose max-edit 4").unwrap());
    assert!(game.status.contains("OBSERVER LOCK"));
    game.execute(parse("quest rsa").unwrap());
    assert!(game.status.contains("OBSERVER LOCK"));

    assert_eq!(game.world.revision(), world_revision);
    assert_eq!(game.governance.revision(), governance_revision);
    assert!(game.learning_events.is_empty());
}

#[test]
fn custom_session_identity_is_the_local_governance_identity() {
    let game = Game::starter_session("flo_01", SessionRole::Player).unwrap();
    assert_eq!(game.player.id, "flo_01");
    assert!(game.governance.electorate().contains("flo_01"));
    assert!(!game.governance.electorate().contains("local-player"));
    assert!(Game::starter_session("bad identity", SessionRole::Player).is_err());
}

#[test]
fn exploration_commands_remain_in_the_public_line_protocol() {
    assert_eq!(parse("pulse").unwrap(), Command::Pulse);
    assert_eq!(parse("objectives").unwrap(), Command::Objectives);
    assert_eq!(parse("inventory").unwrap(), Command::Inventory);
    assert_eq!(parse("whoami").unwrap(), Command::SessionInfo);
    assert_eq!(parse("visit").unwrap(), Command::Visit);
}
