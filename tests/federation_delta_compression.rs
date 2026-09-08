use dialectic_grid::federation::delta::{compress, decompress};
use dialectic_grid::world::{CellDelta, Coord, MaterialId};

#[test]
fn contiguous_world_edit_round_trips_and_is_materially_smaller_than_dgf_cell_tuples() {
    let changes = (0..128)
        .map(|index| CellDelta {
            coord: Coord::new(2 + index % 32, 3 + index / 32),
            before: MaterialId::Concrete,
            after: if index % 2 == 0 {
                MaterialId::NeonGrid
            } else {
                MaterialId::StudyMat
            },
        })
        .collect::<Vec<_>>();

    let packed = compress(&changes).unwrap();
    assert_eq!(decompress(&packed).unwrap(), changes);

    // DGF1 stores x:i32 + y:i32 + before:u16 + after:u16 = 12 bytes per cell.
    let uncompressed_cell_bytes = changes.len() * 12;
    assert!(
        packed.len() * 3 < uncompressed_cell_bytes,
        "expected >3x reduction; packed={} raw={uncompressed_cell_bytes}",
        packed.len()
    );
}

#[test]
fn coordinate_jumps_and_negative_coordinates_round_trip_exactly() {
    let changes = vec![
        CellDelta {
            coord: Coord::new(-2_000_000_000, 2_000_000_000),
            before: MaterialId::ArchiveSteel,
            after: MaterialId::CipherGlass,
        },
        CellDelta {
            coord: Coord::new(2_000_000_000, -2_000_000_000),
            before: MaterialId::Brick,
            after: MaterialId::InkWall,
        },
    ];
    let packed = compress(&changes).unwrap();
    assert_eq!(decompress(&packed).unwrap(), changes);
}

#[test]
fn malformed_and_conflicting_compressed_deltas_fail_closed() {
    let duplicate = vec![
        CellDelta {
            coord: Coord::new(4, 4),
            before: MaterialId::Concrete,
            after: MaterialId::Brick,
        },
        CellDelta {
            coord: Coord::new(4, 4),
            before: MaterialId::Brick,
            after: MaterialId::InkWall,
        },
    ];
    assert!(compress(&duplicate).is_err());

    let one = vec![CellDelta {
        coord: Coord::new(4, 4),
        before: MaterialId::Concrete,
        after: MaterialId::Brick,
    }];
    let mut packed = compress(&one).unwrap();
    packed.push(0);
    assert!(decompress(&packed).is_err());

    let mut bad_material = compress(&one).unwrap();
    *bad_material.last_mut().unwrap() |= 0b1100_0000;
    assert!(decompress(&bad_material).is_err());
}
