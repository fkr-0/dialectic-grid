use dialectic_grid::command::{parse, Command};
use dialectic_grid::render::{render_with_options, RenderOptions};
use dialectic_grid::world::{
    Coord, DistrictId, EditOperation, HazardKind, MaterialId, World, WORLD_HAZARDS,
};
use dialectic_grid::{Game, SessionRole, MAX_SIGNAL_INTEGRITY};

#[test]
fn starter_hazards_are_stable_passable_world_owned_coordinates() {
    let first = World::starter();
    let second = World::starter();
    assert_eq!(first.hazards, second.hazards);
    assert_eq!(first.hazards, WORLD_HAZARDS);
    assert_eq!(first.hazards.len(), 5);

    for hazard in &first.hazards {
        assert!(
            first.is_passable(hazard.coord),
            "{} must remain traversable",
            hazard.id
        );
        assert!(
            !first.can_actor_edit("builder-7", hazard.coord),
            "{} is world-owned overlay content",
            hazard.id
        );
    }
}

#[test]
fn active_archive_static_drains_integrity_while_open_stacks_is_safe() {
    let mut active = Game::starter();
    active.player.pos = Coord::new(65, 11);
    active.execute(Command::Move(1, 0));
    assert_eq!(active.player.pos, Coord::new(66, 11));
    assert_eq!(active.exploration.signal_integrity(), 4);
    assert_eq!(active.exploration.hazard_contacts(), 1);
    assert!(active.status.contains("HAZARD HIT"), "{}", active.status);
    assert!(
        active.status.contains("archive-static"),
        "{}",
        active.status
    );

    let mut dormant = Game::starter();
    for _ in 0..7 {
        dormant.exploration.advance();
    }
    dormant.player.pos = Coord::new(65, 11);
    dormant.execute(Command::Move(1, 0));
    assert_eq!(dormant.exploration.signal_integrity(), MAX_SIGNAL_INTEGRITY);
    assert_eq!(dormant.exploration.hazard_contacts(), 0);
    assert!(
        dormant.status.contains("HAZARD DORMANT"),
        "{}",
        dormant.status
    );
}

#[test]
fn neon_and_study_surfaces_are_player_routable_integrity_ground() {
    let mut game = Game::starter();
    game.exploration.apply_hazard(HazardKind::ArchiveStatic);
    assert_eq!(game.exploration.signal_integrity(), 4);

    // The authored Cypher Yard plaza at x=16..31,y=7..12 is neon grid.
    game.player.pos = Coord::new(15, 9);
    game.execute(Command::Move(1, 0));
    assert_eq!(game.world.tile(game.player.pos), Some(MaterialId::NeonGrid));
    assert_eq!(game.exploration.signal_integrity(), 5);
    assert!(game.status.contains("SIGNAL GROUND +1"), "{}", game.status);
}

#[test]
fn exhausted_signal_integrity_desyncs_to_the_current_district_entrance() {
    let mut game = Game::starter();
    game.exploration.apply_hazard(HazardKind::ArchiveStatic);
    game.exploration.apply_hazard(HazardKind::ArchiveStatic);
    assert_eq!(game.exploration.signal_integrity(), 2);

    // A move from tick 15 enters prime-cypher, when Signal Feedback is active.
    for _ in 0..15 {
        game.exploration.advance();
    }
    game.player.pos = Coord::new(104, 11);
    game.execute(Command::Move(1, 0));

    assert_eq!(
        game.player.pos,
        Coord::new(DistrictId::SignalVault.min_x(), 11)
    );
    assert_eq!(game.exploration.signal_integrity(), MAX_SIGNAL_INTEGRITY);
    assert_eq!(game.exploration.hazard_contacts(), 3);
    assert_eq!(game.exploration.desyncs(), 1);
    assert!(game.status.contains("HAZARD DESYNC"), "{}", game.status);
    assert!(game.status.contains("signal-feedback"), "{}", game.status);
}

#[test]
fn observer_crosses_hazards_without_mutating_local_gameplay_state() {
    let mut observer = Game::starter_session("spectator-7", SessionRole::Observer).unwrap();
    observer.player.pos = Coord::new(65, 11);
    observer.execute(Command::Move(1, 0));
    assert_eq!(observer.player.pos, Coord::new(66, 11));
    assert_eq!(observer.exploration.tick(), 0);
    assert_eq!(
        observer.exploration.signal_integrity(),
        MAX_SIGNAL_INTEGRITY
    );
    assert_eq!(observer.exploration.hazard_contacts(), 0);
    assert!(
        observer.status.contains("OBSERVE STEP"),
        "{}",
        observer.status
    );
}

#[test]
fn adjacent_hazard_terrain_remains_governed_editable_content() {
    let mut world = World::starter();
    let event = world
        .apply_edit_authorized(
            "builder-7",
            EditOperation::Set {
                coord: Coord::new(67, 11),
                material: MaterialId::Brick,
            },
            &[],
            23,
        )
        .unwrap();
    assert_eq!(event.governance_revision, Some(23));
    assert_eq!(event.changes[0].coord, Coord::new(67, 11));
    assert_eq!(world.tile(Coord::new(67, 11)), Some(MaterialId::Brick));
}

#[test]
fn hazard_deck_is_public_observer_safe_protocol_and_visible_in_terminal_view() {
    assert_eq!(parse("hazards").unwrap(), Command::Hazards);
    assert_eq!(parse("danger").unwrap(), Command::Hazards);
    assert!(Command::Hazards.observer_safe());

    let mut game = Game::starter();
    game.player.pos = Coord::new(64, 11);
    game.execute(Command::Hazards);
    assert!(game.status.contains("archive-static@66,11:active:2"));

    let frame = render_with_options(&game, RenderOptions::new(80, 24, false));
    assert!(
        frame.contains('^'),
        "hazard glyph must be visible in district viewport"
    );
}
