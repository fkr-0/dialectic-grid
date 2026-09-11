use dialectic_grid::command::Command;
use dialectic_grid::exploration::SessionRole;
use dialectic_grid::world::{
    district_at, Coord, DistrictId, EditOperation, MaterialId, World, DISTRICT_GATE_Y,
    DISTRICT_WIDTH, WORLD_HEIGHT, WORLD_WIDTH,
};
use dialectic_grid::Game;

#[test]
fn starter_world_has_three_stable_global_districts_and_deterministic_terrain() {
    let first = World::starter();
    let second = World::starter();
    assert_eq!((first.width(), first.height()), (WORLD_WIDTH, WORLD_HEIGHT));
    assert_eq!(
        first, second,
        "starter generation must be replay deterministic"
    );
    assert_eq!(district_at(Coord::new(4, 4)), Some(DistrictId::CypherYard));
    assert_eq!(
        district_at(Coord::new(DISTRICT_WIDTH + 4, 4)),
        Some(DistrictId::ArchiveAnnex)
    );
    assert_eq!(
        district_at(Coord::new(DISTRICT_WIDTH * 2 + 4, 4)),
        Some(DistrictId::SignalVault)
    );
    assert!(first.is_passable(Coord::new(DISTRICT_WIDTH - 1, DISTRICT_GATE_Y)));
    assert!(first.is_passable(Coord::new(DISTRICT_WIDTH, DISTRICT_GATE_Y)));
    assert!(first.is_passable(Coord::new(DISTRICT_WIDTH * 2 - 1, DISTRICT_GATE_Y)));
    assert!(first.is_passable(Coord::new(DISTRICT_WIDTH * 2, DISTRICT_GATE_Y)));
}

#[test]
fn governed_edits_use_global_coordinates_and_provenance_in_new_districts() {
    let mut world = World::starter();
    let coord = Coord::new(60, DISTRICT_GATE_Y);
    let event = world
        .apply_edit_authorized(
            "builder-7",
            EditOperation::Set {
                coord,
                material: MaterialId::Brick,
            },
            &[],
            17,
        )
        .unwrap();
    assert_eq!(event.governance_revision, Some(17));
    assert_eq!(event.changes.len(), 1);
    assert_eq!(event.changes[0].coord, coord);
    assert_eq!(
        district_at(event.changes[0].coord),
        Some(DistrictId::ArchiveAnnex)
    );
    assert!(!world.can_actor_edit("builder-7", Coord::new(58, 4)));
}

#[test]
fn signal_cache_and_gate_route_is_bounded_idempotent_and_required_for_players() {
    let mut game = Game::starter();
    game.player.pos = Coord::new(95, DISTRICT_GATE_Y);
    game.execute(Command::Move(1, 0));
    assert_eq!(game.player.pos, Coord::new(95, DISTRICT_GATE_Y));
    assert!(game.status.contains("SIGNAL GATE LOCK"));

    game.player.pos = Coord::new(58, 5);
    game.execute(Command::Visit);
    assert_eq!(game.exploration.signal_shards(), 1);
    game.execute(Command::Visit);
    assert_eq!(
        game.exploration.signal_shards(),
        1,
        "cache reward is one-shot"
    );

    game.player.pos = Coord::new(78, 13);
    game.execute(Command::Visit);
    assert_eq!(game.exploration.signal_shards(), 2);

    game.player.pos = Coord::new(95, DISTRICT_GATE_Y);
    game.execute(Command::Visit);
    assert!(game.exploration.signal_gate_unlocked());
    assert_eq!(game.exploration.signal_shards(), 0);
    game.execute(Command::Visit);
    assert_eq!(
        game.exploration.signal_shards(),
        0,
        "unlock cannot spend twice"
    );

    game.execute(Command::Move(1, 0));
    assert_eq!(
        game.world.district(game.player.pos),
        Some(DistrictId::SignalVault)
    );
    assert!(game.exploration.visited_district(DistrictId::SignalVault));
}

#[test]
fn observer_crosses_as_viewpoint_without_claiming_or_advancing_local_state() {
    let mut observer = Game::starter_session("spectator", SessionRole::Observer).unwrap();
    observer.player.pos = Coord::new(58, 5);
    observer.execute(Command::Visit);
    assert_eq!(observer.exploration.signal_shards(), 0);
    assert!(observer.status.contains("OBSERVER LOCK"));

    let tick = observer.exploration.tick();
    observer.player.pos = Coord::new(95, DISTRICT_GATE_Y);
    observer.execute(Command::Move(1, 0));
    assert_eq!(observer.player.pos, Coord::new(96, DISTRICT_GATE_Y));
    assert_eq!(observer.exploration.tick(), tick);
    assert!(!observer.exploration.signal_gate_unlocked());
    assert!(!observer
        .exploration
        .visited_district(DistrictId::SignalVault));
}
