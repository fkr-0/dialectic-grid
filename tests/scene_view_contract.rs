//! Independent candidate fixture oracle. No production scene serializer is implied.
use std::collections::BTreeSet;

use dialectic_grid::world::{Coord, MaterialId, DISTRICTS, WORLD_HEIGHT, WORLD_WIDTH};

const FILES: [(&str, &str); 8] = [
    (
        "viewport-clipping",
        include_str!("../fixtures/scene-view-v1/viewport-clipping.scene"),
    ),
    (
        "district-seam",
        include_str!("../fixtures/scene-view-v1/district-seam.scene"),
    ),
    (
        "hazard-encounter",
        include_str!("../fixtures/scene-view-v1/hazard-encounter.scene"),
    ),
    ("edit", include_str!("../fixtures/scene-view-v1/edit.scene")),
    (
        "stale-delta",
        include_str!("../fixtures/scene-view-v1/stale-delta.scene"),
    ),
    (
        "unknown-material",
        include_str!("../fixtures/scene-view-v1/unknown-material.scene"),
    ),
    (
        "invalid-dimensions",
        include_str!("../fixtures/scene-view-v1/invalid-dimensions.scene"),
    ),
    (
        "missing-delta",
        include_str!("../fixtures/scene-view-v1/missing-delta.scene"),
    ),
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Scene {
    tiles: Vec<u8>,
    world: u64,
    rules: u64,
    tick: u64,
    viewport: (i32, i32, i32, i32),
    player: Option<(i32, i32)>,
    overlays: Vec<(String, i32, i32, String)>,
}

// Test-only canonical expanded projection, not a production wire serializer.
fn canonical_bytes(scene: &Scene) -> Vec<u8> {
    let mut out = format!(
        "scene-view-v1|144|20|{}|{}|{}|{:?}|{:?}|{:?}|",
        scene.world, scene.rules, scene.tick, scene.viewport, scene.player, scene.overlays
    )
    .into_bytes();
    out.extend_from_slice(&scene.tiles);
    out
}

fn number(value: &str) -> Result<u64, String> {
    value
        .parse::<u64>()
        .map_err(|_| format!("bad number: {value}"))
}

fn signed(value: &str) -> Result<i32, String> {
    value
        .parse::<i32>()
        .map_err(|_| format!("bad coordinate: {value}"))
}

fn material(value: &str) -> Result<u8, String> {
    let id = u8::try_from(number(value)?).map_err(|_| "material overflow")?;
    (1..=8)
        .contains(&id)
        .then_some(id)
        .ok_or_else(|| format!("unknown material: {id}"))
}

fn index(x: i32, y: i32) -> Result<usize, String> {
    if !(0..WORLD_WIDTH).contains(&x) || !(0..WORLD_HEIGHT).contains(&y) {
        return Err("out of bounds".into());
    }
    Ok((y * WORLD_WIDTH + x) as usize)
}

fn parse_lines(input: &str) -> Result<Vec<Vec<&str>>, String> {
    if input.len() > 32 * 1024 {
        return Err("oversized fixture".into());
    }
    let mut lines = Vec::new();
    for line in input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let parts: Vec<_> = line.split_whitespace().collect();
        if parts.is_empty() || parts.len() > 7 {
            return Err("invalid fixture line".into());
        }
        lines.push(parts);
    }
    Ok(lines)
}

fn single<'a>(lines: &'a [Vec<&str>], key: &str, count: usize) -> Result<&'a [&'a str], String> {
    let matching: Vec<_> = lines.iter().filter(|l| l[0] == key).collect();
    if matching.len() != 1 || matching[0].len() != count {
        return Err(format!("missing/duplicate {key}"));
    }
    Ok(matching[0].as_slice())
}

fn revisions(lines: &[Vec<&str>]) -> Result<(u64, u64, u64), String> {
    let r = single(lines, "revisions", 4)?;
    Ok((number(r[1])?, number(r[2])?, number(r[3])?))
}

fn snapshot(input: &str) -> Result<Scene, String> {
    let lines = parse_lines(input)?;
    if single(&lines, "kind", 2)?[1] != "snapshot"
        || single(&lines, "schema", 2)?[1] != "scene-view-v1"
    {
        return Err("wrong schema/kind".into());
    }
    let size = single(&lines, "size", 3)?;
    if signed(size[1])? != WORLD_WIDTH || signed(size[2])? != WORLD_HEIGHT {
        return Err("wrong dimensions".into());
    }
    let fill = material(single(&lines, "fill", 2)?[1])?;
    let mut tiles = vec![fill; (WORLD_WIDTH * WORLD_HEIGHT) as usize];
    let viewport = single(&lines, "viewport", 5)?;
    let (x, y, w, h) = (
        signed(viewport[1])?,
        signed(viewport[2])?,
        signed(viewport[3])?,
        signed(viewport[4])?,
    );
    if w <= 0
        || w > 48
        || h <= 0
        || h > 20
        || x < 0
        || y < 0
        || x + w > WORLD_WIDTH
        || y + h > WORLD_HEIGHT
    {
        return Err("bad viewport".into());
    }
    let player = lines
        .iter()
        .filter(|l| l[0] == "player")
        .collect::<Vec<_>>();
    if player.len() > 1 {
        return Err("duplicate player".into());
    }
    let player = if let Some(p) = player.first() {
        if p.len() != 3 {
            return Err("bad player".into());
        }
        let point = (signed(p[1])?, signed(p[2])?);
        index(point.0, point.1)?;
        Some(point)
    } else {
        None
    };
    let mut last = None;
    for cell in lines.iter().filter(|l| l[0] == "cell") {
        if cell.len() != 4 {
            return Err("bad cell".into());
        }
        let (cx, cy) = (signed(cell[1])?, signed(cell[2])?);
        let i = index(cx, cy)?;
        if last.is_some_and(|prev| i <= prev) {
            return Err("unsorted/duplicate cells".into());
        }
        last = Some(i);
        tiles[i] = material(cell[3])?;
    }
    let mut overlays = Vec::new();
    let mut seen = BTreeSet::new();
    for entry in lines
        .iter()
        .filter(|l| l[0] == "hazard" || l[0] == "encounter")
    {
        if entry.len() != 6 || entry[1].len() > 96 || !seen.insert(entry[1]) {
            return Err("invalid overlay".into());
        }
        let (ox, oy) = (signed(entry[2])?, signed(entry[3])?);
        index(ox, oy)?;
        overlays.push((entry[1].to_string(), ox, oy, entry[4].to_string()));
    }
    if overlays
        .iter()
        .filter(|o| o.0.starts_with("hazard."))
        .count()
        > 5
        || overlays.len() > 8
    {
        return Err("overlay bound".into());
    }
    let (world, rules, tick) = revisions(&lines)?;
    Ok(Scene {
        tiles,
        world,
        rules,
        tick,
        viewport: (x, y, w, h),
        player,
        overlays,
    })
}

fn apply_delta(current: &mut Scene, input: &str) -> Result<(), String> {
    let lines = parse_lines(input)?;
    if single(&lines, "kind", 2)?[1] != "delta"
        || single(&lines, "schema", 2)?[1] != "scene-view-v1"
    {
        return Err("wrong schema/kind".into());
    }
    let base = single(&lines, "base", 4)?;
    let (bt, bw, br) = (number(base[1])?, number(base[2])?, number(base[3])?);
    let (world, rules, tick) = revisions(&lines)?;
    if (bt, bw, br) != (current.tick, current.world, current.rules)
        || tick != bt.checked_add(1).ok_or("tick overflow")?
        || world < bw
        || world > bw.saturating_add(1)
        || rules < br
    {
        return Err("stale/gap/revision mismatch".into());
    }
    let mut staged = current.clone();
    let mut last = None;
    let mut count = 0;
    for change in lines.iter().filter(|l| l[0] == "change") {
        if change.len() != 5 {
            return Err("bad change".into());
        }
        let i = index(signed(change[1])?, signed(change[2])?)?;
        if last.is_some_and(|prev| i <= prev) {
            return Err("unsorted/duplicate change".into());
        }
        last = Some(i);
        let before = material(change[3])?;
        let after = material(change[4])?;
        if current.tiles[i] != before || before == after {
            return Err("precondition mismatch".into());
        }
        staged.tiles[i] = after;
        count += 1;
    }
    if (world > bw) != (count > 0) {
        return Err("world revision/change mismatch".into());
    }
    staged.world = world;
    staged.rules = rules;
    staged.tick = tick;
    *current = staged;
    Ok(())
}

fn initial() -> Scene {
    snapshot(include_str!(
        "../fixtures/scene-view-v1/hazard-encounter.scene"
    ))
    .unwrap()
}

#[test]
fn all_canonical_fixtures_are_deterministic_and_expectations_hold() {
    for (name, input) in FILES {
        let lines = parse_lines(input).unwrap();
        let expected = single(&lines, "expect", 2).unwrap()[1];
        let result = if single(&lines, "kind", 2).unwrap()[1] == "snapshot" {
            snapshot(input).map(|_| ())
        } else {
            apply_delta(&mut initial(), input)
        };
        assert_eq!(result.is_ok(), expected == "accept", "{name}: {result:?}");
        assert_eq!(
            parse_lines(input).unwrap(),
            lines,
            "non-deterministic fixture {name}"
        );
        if expected == "accept" && single(&lines, "kind", 2).unwrap()[1] == "snapshot" {
            let left = snapshot(input).unwrap();
            let right = snapshot(input).unwrap();
            assert_eq!(canonical_bytes(&left), canonical_bytes(&right));
            assert!(canonical_bytes(&left).len() >= 2880);
        }
    }
}

#[test]
fn world_extent_and_district_seams_are_not_truncated_to_a_viewport() {
    assert_eq!((WORLD_WIDTH, WORLD_HEIGHT), (144, 20));
    assert_eq!(
        DISTRICTS.map(|d| (d.min.x, d.max.x)),
        [(0, 47), (48, 95), (96, 143)]
    );
    let scene = snapshot(FILES[1].1).unwrap();
    assert_eq!(scene.tiles.len(), 2880);
    for (x, expected) in [(47, 2), (48, 5), (95, 7), (96, 8)] {
        assert_eq!(scene.tiles[index(x, 11).unwrap()], expected);
    }
    assert_eq!(index(143, 19).unwrap(), 2879);
    let clipped = snapshot(FILES[0].1).unwrap();
    assert_eq!(clipped.tiles[index(95, 0).unwrap()], 2); // hidden outside viewport, still retained
    assert_eq!(clipped.tiles[2879], 8);
    assert_eq!(MaterialId::ALL.len(), 8);
    assert_eq!(Coord::new(143, 19).x, 143);
}

#[test]
fn atomic_failures_leave_all_scene_and_graphics_free_fields_unchanged() {
    for name in ["stale-delta", "missing-delta"] {
        let mut scene = initial();
        let before = scene.clone();
        let input = FILES.iter().find(|(n, _)| *n == name).unwrap().1;
        assert!(apply_delta(&mut scene, input).is_err());
        assert_eq!(scene, before);
    }
    for malformed in [
        "kind delta\nschema scene-view-v1\nbase 12 2 1\nrevisions 3 1 13\nchange 66 11 1 5\nchange 143 19 2 8\n",
        "kind delta\nschema scene-view-v1\nbase 12 2 1\nrevisions 3 1 13\nchange 143 19 1 8\nchange 66 11 1 5\n",
        "kind delta\nschema scene-view-v1\nbase 12 2 1\nrevisions 3 1 13\nchange 66 11 1 99\n",
    ] {
        let mut scene=initial();let before=scene.clone();
        assert!(apply_delta(&mut scene,malformed).is_err());assert_eq!(scene,before);
    }
}

#[test]
fn accepted_edit_changes_only_projection_not_game_authority() {
    let mut scene = initial();
    let before = scene.clone();
    apply_delta(&mut scene, FILES[3].1).unwrap();
    assert_eq!((scene.world, scene.rules, scene.tick), (3, 1, 13));
    assert_eq!(scene.tiles[index(143, 19).unwrap()], 8);
    assert_eq!(scene.tiles[index(66, 11).unwrap()], 5);
    assert_eq!(scene.player, before.player);
    assert_eq!(scene.overlays, before.overlays);
    // Scene is entirely data: no graphics handles, collision hooks, governance vote or mutation command.
}
