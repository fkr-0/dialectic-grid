use dialectic_grid::command::{parse, Command};
use dialectic_grid::game::{Game, GameMode};
use dialectic_grid::world::{Coord, EditOperation, MaterialId, World};

#[test]
fn constructed_solid_tiles_collide_immediately() {
    let mut game = Game::starter();
    game.execute(Command::Builder(Some(true)));
    game.execute(Command::SelectMaterial("brick".into()));
    let target = game.player.pos.offset(1, 0);
    game.execute(Command::Put(target));
    assert_eq!(game.world.tile(target), Some(MaterialId::Brick));

    let before = game.player.pos;
    game.execute(Command::Move(1, 0));
    assert_eq!(game.player.pos, before);
    assert!(game.status.contains("BLOCKED"));
}

#[test]
fn edit_event_revision_and_delta_replay_are_deterministic() {
    let mut source = World::starter();
    let mut replica = source.clone();
    let operation = EditOperation::Line {
        start: Coord::new(3, 6),
        end: Coord::new(8, 6),
        material: MaterialId::Brick,
    };

    let event = source
        .apply_edit("builder-7", operation.clone(), &[])
        .unwrap();
    assert_eq!(event.base_revision, 0);
    assert_eq!(event.revision, 1);
    assert_eq!(event.event_id.sequence, 1);
    assert_eq!(event.changes.len(), 6);

    replica.apply_delta(&event).unwrap();
    assert_eq!(source, replica);

    let mut source_again = World::starter();
    let same = source_again
        .apply_edit("builder-7", operation, &[])
        .unwrap();
    assert_eq!(event, same);
}

#[test]
fn oversized_or_protected_edits_fail_without_revision_change() {
    let mut world = World::starter();
    world.rules.max_edit_cells = 4;
    let revision = world.revision();

    let too_large = world.apply_edit(
        "guest",
        EditOperation::Line {
            start: Coord::new(2, 2),
            end: Coord::new(8, 2),
            material: MaterialId::Brick,
        },
        &[],
    );
    assert!(too_large.is_err());
    assert_eq!(world.revision(), revision);

    let protected = world.apply_edit(
        "guest",
        EditOperation::Set {
            coord: Coord::new(40, 3),
            material: MaterialId::Brick,
        },
        &[],
    );
    assert!(protected.is_err());
    assert_eq!(world.revision(), revision);
}

#[test]
fn builder_mode_and_command_parser_drive_real_world_state() {
    let mut game = Game::starter();
    assert_eq!(game.mode, GameMode::Explore);
    for text in ["build on", "mat ink-wall", "put 6 4"] {
        let command = parse(text).unwrap();
        game.execute(command);
    }
    assert_eq!(game.mode, GameMode::Builder);
    assert_eq!(game.world.tile(Coord::new(6, 4)), Some(MaterialId::InkWall));
    assert_eq!(game.world.revision(), 1);
    assert_eq!(game.events.len(), 1);
}

#[test]
fn cannot_build_solid_material_on_player_cell() {
    let mut game = Game::starter();
    game.execute(Command::Builder(Some(true)));
    let player = game.player.pos;
    game.execute(Command::Put(player));
    assert_eq!(game.world.tile(player), Some(MaterialId::Concrete));
    assert_eq!(game.world.revision(), 0);
    assert!(game.status.contains("trap an occupant"));
}
