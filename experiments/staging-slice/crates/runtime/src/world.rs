use dg_domain::{
    District, GovernableState, Npc, Position, Tile, WorldObject, WORLD_HEIGHT, WORLD_WIDTH,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct WorldMap {
    tiles: Vec<Tile>,
    pub districts: BTreeMap<Position, District>,
}

impl Default for WorldMap {
    fn default() -> Self {
        let mut tiles = vec![Tile::Floor; (WORLD_WIDTH * WORLD_HEIGHT) as usize];
        for x in 0..WORLD_WIDTH {
            set_raw(&mut tiles, Position { x, y: 0 }, Tile::Wall);
            set_raw(
                &mut tiles,
                Position {
                    x,
                    y: WORLD_HEIGHT - 1,
                },
                Tile::Wall,
            );
        }
        for y in 0..WORLD_HEIGHT {
            set_raw(&mut tiles, Position { x: 0, y }, Tile::Wall);
            set_raw(
                &mut tiles,
                Position {
                    x: WORLD_WIDTH - 1,
                    y,
                },
                Tile::Wall,
            );
        }

        // Four districts radiate from a central commons. Separators are porous;
        // only the south gate is governance-controlled.
        for y in 1..WORLD_HEIGHT - 1 {
            if !matches!(y, 3 | 7 | 11) {
                set_raw(&mut tiles, Position { x: 10, y }, Tile::Wall);
                set_raw(&mut tiles, Position { x: 21, y }, Tile::Wall);
            }
        }
        for x in 1..WORLD_WIDTH - 1 {
            if !matches!(x, 5 | 15 | 26) {
                set_raw(&mut tiles, Position { x, y: 10 }, Tile::Wall);
            }
        }
        set_raw(&mut tiles, Position { x: 15, y: 10 }, Tile::GateClosed);
        for x in 22..31 {
            if x % 2 == 0 {
                set_raw(&mut tiles, Position { x, y: 5 }, Tile::Water);
            }
        }

        let mut districts = BTreeMap::new();
        for y in 1..WORLD_HEIGHT - 1 {
            for x in 1..WORLD_WIDTH - 1 {
                let district = if (11..=20).contains(&x) && (5..=9).contains(&y) {
                    District::Commons
                } else if x <= 10 && y <= 10 {
                    District::SisypheanSteps
                } else if x >= 21 && y <= 10 {
                    District::CompilerYard
                } else if x <= 15 {
                    District::WallOfNames
                } else {
                    District::ArchiveLine
                };
                districts.insert(Position { x, y }, district);
            }
        }
        Self { tiles, districts }
    }
}

impl WorldMap {
    pub fn tile(&self, pos: Position, governable: &GovernableState) -> Tile {
        if pos.x < 0 || pos.y < 0 || pos.x >= WORLD_WIDTH || pos.y >= WORLD_HEIGHT {
            return Tile::Wall;
        }
        let tile = self.tiles[index(pos)];
        if pos == (Position { x: 15, y: 10 }) && governable.public_gate_open {
            Tile::GateOpen
        } else {
            tile
        }
    }

    pub fn walkable(&self, pos: Position, governable: &GovernableState) -> bool {
        self.tile(pos, governable).walkable()
    }

    pub fn district(&self, pos: Position) -> District {
        self.districts
            .get(&pos)
            .copied()
            .unwrap_or(District::Commons)
    }

    pub fn rows(
        &self,
        governable: &GovernableState,
        players: impl Iterator<Item = (String, Position)>,
        npcs: &[Npc],
        objects: &[WorldObject],
    ) -> Vec<String> {
        let mut grid = vec![vec![' '; WORLD_WIDTH as usize]; WORLD_HEIGHT as usize];
        for y in 0..WORLD_HEIGHT {
            for x in 0..WORLD_WIDTH {
                grid[y as usize][x as usize] = self.tile(Position { x, y }, governable).glyph();
            }
        }
        for object in objects {
            grid[object.position.y as usize][object.position.x as usize] = object.glyph;
        }
        for npc in npcs {
            grid[npc.position.y as usize][npc.position.x as usize] = 'N';
        }
        for (id, pos) in players {
            let glyph = id.chars().next().unwrap_or('@').to_ascii_uppercase();
            grid[pos.y as usize][pos.x as usize] = glyph;
        }
        grid.into_iter()
            .map(|row| row.into_iter().collect())
            .collect()
    }
}

pub fn starter_npcs() -> Vec<Npc> {
    vec![
        Npc {
            id: "mara".into(),
            name: "Mara, keeper of the stone".into(),
            position: Position { x: 4, y: 4 },
            district: District::SisypheanSteps,
        },
        Npc {
            id: "lambda".into(),
            name: "Lambda, relay mechanic".into(),
            position: Position { x: 25, y: 3 },
            district: District::CompilerYard,
        },
        Npc {
            id: "line".into(),
            name: "Line, wall archivist".into(),
            position: Position { x: 6, y: 12 },
            district: District::WallOfNames,
        },
    ]
}

pub fn starter_objects() -> Vec<WorldObject> {
    vec![
        WorldObject {
            id: "stone".into(),
            glyph: 'O',
            position: Position { x: 3, y: 6 },
            description: "A stone engraved with changing questions.".into(),
        },
        WorldObject {
            id: "relay".into(),
            glyph: 'R',
            position: Position { x: 27, y: 7 },
            description: "A low-bandwidth federation relay.".into(),
        },
        WorldObject {
            id: "mural".into(),
            glyph: 'M',
            position: Position { x: 8, y: 12 },
            description: "A legal community wall awaiting a composition.".into(),
        },
        WorldObject {
            id: "coop-plinth".into(),
            glyph: '&',
            position: Position { x: 16, y: 7 },
            description: "Two voices must describe opposing readings before it unlocks.".into(),
        },
    ]
}

fn index(pos: Position) -> usize {
    (pos.y * WORLD_WIDTH + pos.x) as usize
}

fn set_raw(tiles: &mut [Tile], pos: Position, tile: Tile) {
    let idx = index(pos);
    tiles[idx] = tile;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn governance_gate_changes_collision_and_visible_glyph() {
        let map = WorldMap::default();
        let mut g = GovernableState::default();
        let gate = Position { x: 15, y: 10 };
        assert!(!map.walkable(gate, &g));
        assert_eq!(map.tile(gate, &g).glyph(), '+');
        g.public_gate_open = true;
        assert!(map.walkable(gate, &g));
        assert_eq!(map.tile(gate, &g).glyph(), '/');
    }

    #[test]
    fn starter_world_contains_multiple_thematic_districts() {
        let map = WorldMap::default();
        assert_eq!(
            map.district(Position { x: 4, y: 4 }),
            District::SisypheanSteps
        );
        assert_eq!(
            map.district(Position { x: 25, y: 3 }),
            District::CompilerYard
        );
        assert_eq!(
            map.district(Position { x: 6, y: 12 }),
            District::WallOfNames
        );
    }

    #[test]
    fn property_world_bounds_and_render_dimensions_hold_for_every_edge_cell() {
        let map = WorldMap::default();
        let g = GovernableState::default();
        for x in 0..WORLD_WIDTH {
            assert!(!map.walkable(Position { x, y: 0 }, &g));
            assert!(!map.walkable(Position { x, y: WORLD_HEIGHT - 1 }, &g));
        }
        for y in 0..WORLD_HEIGHT {
            assert!(!map.walkable(Position { x: 0, y }, &g));
            assert!(!map.walkable(Position { x: WORLD_WIDTH - 1, y }, &g));
        }
        let rows = map.rows(&g, std::iter::empty(), &starter_npcs(), &starter_objects());
        assert_eq!(rows.len(), WORLD_HEIGHT as usize);
        assert!(rows.iter().all(|row| row.chars().count() == WORLD_WIDTH as usize));
    }
}
