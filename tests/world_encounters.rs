use dialectic_grid::command::{parse, Command};
use dialectic_grid::exploration::{roaming_encounter, MAX_FIELD_NOTES, MAX_SIGNAL_INTEGRITY};
use dialectic_grid::render::{render_with_options, RenderOptions};
use dialectic_grid::world::{Coord, DistrictId, HazardKind, World};
use dialectic_grid::{Game, SessionRole};

#[test]
fn roaming_schedule_is_deterministic_varied_and_kept_on_safe_district_spines() {
    let world = World::starter();
    for district in DistrictId::ALL {
        let mut distinct_coords = Vec::new();
        let mut distinct_kinds = Vec::new();
        for cycle in 0..16 {
            let encounter = roaming_encounter(district, cycle);
            assert_eq!(encounter, roaming_encounter(district, cycle));
            assert_eq!(encounter.district, district);
            assert_eq!(world.district(encounter.coord), Some(district));
            assert!(world.is_passable(encounter.coord));
            assert!(world.fixture_at(encounter.coord).is_none());
            assert!(world.hazard_at(encounter.coord).is_none());
            if !distinct_coords.contains(&encounter.coord) {
                distinct_coords.push(encounter.coord);
            }
            if !distinct_kinds.contains(&encounter.kind) {
                distinct_kinds.push(encounter.kind);
            }
        }
        assert!(
            distinct_coords.len() >= 3,
            "{district:?} encounter route barely varies"
        );
        assert!(
            distinct_kinds.len() >= 2,
            "{district:?} encounter cast barely varies"
        );
    }
}

#[test]
fn player_logs_one_roaming_contact_per_district_cycle_and_renderer_hides_spent_contact() {
    let mut game = Game::starter();
    let encounter = roaming_encounter(DistrictId::CypherYard, game.exploration.cycle());

    // Keep the viewport pinned to Cypher Yard origin while checking the overlay cell.
    game.player.pos = Coord::new(4, 4);
    let before = render_with_options(&game, RenderOptions::new(80, 24, false));
    let before_row = before.lines().nth(13).unwrap_or_default().as_bytes();
    assert_eq!(
        before_row.get(3 + encounter.coord.x as usize),
        Some(&b'&'),
        "live roaming contact must occupy its exact map cell"
    );

    game.player.pos = encounter.coord.offset(0, -1);
    game.execute(Command::Visit);
    assert!(game.status.contains("ROAMING FIND"), "{}", game.status);
    assert_eq!(game.exploration.field_notes(), 1);
    assert!(game.exploration.encounter_claimed(DistrictId::CypherYard));

    game.player.pos = Coord::new(4, 4);
    let after = render_with_options(&game, RenderOptions::new(80, 24, false));
    let after_row = after.lines().nth(13).unwrap_or_default().as_bytes();
    assert_ne!(
        after_row.get(3 + encounter.coord.x as usize),
        Some(&b'&'),
        "spent contact should leave its map cell until the next cycle"
    );
    assert!(game.roaming_encounter_at(encounter.coord).is_none());

    game.player.pos = encounter.coord.offset(0, -1);
    game.execute(Command::Visit);
    assert!(game.status.contains("already logged"), "{}", game.status);
    assert_eq!(game.exploration.field_notes(), 1);
}

#[test]
fn field_notes_form_a_bounded_hazard_repair_loop_at_afterimage_terminal() {
    let mut game = Game::starter();
    let encounter = roaming_encounter(DistrictId::CypherYard, 0);
    game.player.pos = encounter.coord;
    game.execute(Command::Visit);
    assert_eq!(game.exploration.field_notes(), 1);

    game.exploration.apply_hazard(HazardKind::ArchiveStatic);
    assert_eq!(game.exploration.signal_integrity(), 4);

    game.player.pos = Coord::new(118, 6);
    game.execute(Command::Visit);
    assert!(game.status.contains("FIELD GROUND"), "{}", game.status);
    assert_eq!(game.exploration.signal_integrity(), MAX_SIGNAL_INTEGRITY);
    assert_eq!(game.exploration.field_notes(), 0);

    game.execute(Command::Visit);
    assert!(
        game.status.contains("grounding unavailable"),
        "{}",
        game.status
    );
    assert_eq!(game.exploration.field_notes(), 0);
}

#[test]
fn encounter_folio_is_bounded_and_rejects_overflow_without_mutation() {
    let mut game = Game::starter();
    for cycle in 0..u64::from(MAX_FIELD_NOTES) {
        while game.exploration.cycle() < cycle {
            for _ in 0..32 {
                game.exploration.advance();
            }
        }
        let encounter = roaming_encounter(DistrictId::CypherYard, cycle);
        game.player.pos = encounter.coord;
        game.execute(Command::Visit);
    }
    assert_eq!(game.exploration.field_notes(), MAX_FIELD_NOTES);

    for _ in 0..32 {
        game.exploration.advance();
    }
    let encounter = roaming_encounter(DistrictId::CypherYard, game.exploration.cycle());
    game.player.pos = encounter.coord;
    game.execute(Command::Visit);
    assert!(game.status.contains("folio is full"), "{}", game.status);
    assert_eq!(game.exploration.field_notes(), MAX_FIELD_NOTES);
}

#[test]
fn observer_can_inspect_roaming_schedule_but_cannot_claim_local_rewards() {
    let mut observer = Game::starter_session("spectator-enc", SessionRole::Observer).unwrap();
    observer.execute(Command::Encounters);
    assert!(
        observer.status.contains("ROAMING DECK"),
        "{}",
        observer.status
    );

    let encounter = roaming_encounter(DistrictId::CypherYard, 0);
    observer.player.pos = encounter.coord;
    observer.execute(Command::Visit);
    assert!(
        observer.status.contains("OBSERVER LOCK"),
        "{}",
        observer.status
    );
    assert_eq!(observer.exploration.field_notes(), 0);
    assert!(!observer
        .exploration
        .encounter_claimed(DistrictId::CypherYard));
}

#[test]
fn encounter_deck_is_additive_observer_safe_protocol() {
    assert_eq!(parse("encounters").unwrap(), Command::Encounters);
    assert_eq!(parse("signals").unwrap(), Command::Encounters);
    assert!(Command::Encounters.observer_safe());
}
