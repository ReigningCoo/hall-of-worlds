use super::*;
use shared::wilderness::SCALE;

fn level(width: i64, height: i64, cell: Cell) -> Level {
    let mut level = Level::new(0, 0, width, height);
    for y in 0..height {
        for x in 0..width {
            level.set(x, y, cell);
        }
    }
    level
}

/// Two points side by side: cells near each take its kind, and between them
/// both kinds are mixed.
fn two_points() -> Land {
    Land::Points {
        min_px: 0,
        min_py: 0,
        columns: 2,
        kinds: vec![
            GroundKind::Snow,
            GroundKind::RedSand,
            GroundKind::Snow,
            GroundKind::RedSand,
        ],
    }
}

#[test]
fn cells_near_a_point_take_its_kind() {
    let land = two_points();
    let middle = SCALE / 2;
    for along in [middle - 2, middle, middle + 2] {
        assert_eq!(land.at(along, middle), GroundKind::Snow);
        assert_eq!(land.at(SCALE + along, middle), GroundKind::RedSand);
    }
}

#[test]
fn between_points_the_kinds_are_mixed() {
    let land = two_points();
    let kinds: std::collections::BTreeSet<u8> =
        (0..SCALE).map(|y| land.at(SCALE, y).layer()).collect();
    assert_eq!(kinds.len(), 2, "{kinds:?}");
}

#[test]
fn the_window_reaches_a_point_past_each_side() {
    let land = Land::round((0, 0, SCALE, SCALE), 1000, |at| {
        if at.x == 999 {
            GroundKind::Snow
        } else {
            GroundKind::RedSand
        }
    });
    let Land::Points {
        min_px, columns, ..
    } = land
    else {
        panic!("a window has points");
    };
    assert_eq!((min_px, columns), (-1, 3));
    // The first cell mixes with the point before, wrapped round the planet.
    let kinds: std::collections::BTreeSet<u8> = (0..SCALE * 4)
        .map(|y| land.at(0, y % SCALE).layer())
        .collect();
    assert!(kinds.contains(&GroundKind::Snow.layer()), "{kinds:?}");
}

#[test]
fn a_site_is_all_one_kind() {
    let land = Land::One(GroundKind::Withered);
    assert_eq!(land.at(-40, 900), GroundKind::Withered);
}

#[test]
fn gardens_fields_and_banks_have_their_own_ground() {
    let mut level = level(5, 5, Cell::Ground);
    level.set(0, 0, Cell::Garden);
    level.set(4, 4, Cell::Water);
    level.set(4, 0, Cell::Shallows);
    let land = Land::One(GroundKind::LeafyGrass);
    let layers = cell_layers(&level, &land, &[], false);
    let at = |x: usize, y: usize| layers[y * 5 + x];
    assert_eq!(at(0, 0), GroundKind::Garden.layer());
    assert_eq!(at(3, 3), GroundKind::Mud.layer());
    assert_eq!(at(3, 0), GroundKind::CoastSand.layer());
    assert_eq!(at(1, 2), GroundKind::LeafyGrass.layer());
    // A field with no field told of it is the land's own.
    level.set(2, 2, Cell::Field);
    let layers = cell_layers(&level, &land, &[], false);
    assert_eq!(layers[2 * 5 + 2], GroundKind::LeafyGrass.layer());
}

#[test]
fn sand_and_snow_keep_their_banks() {
    let mut level = level(3, 3, Cell::Ground);
    level.set(1, 1, Cell::Water);
    let land = Land::One(GroundKind::Snow);
    assert!(
        cell_layers(&level, &land, &[], false)
            .iter()
            .enumerate()
            .all(|(index, &layer)| index == 4 || layer == GroundKind::Snow.layer())
    );
}
