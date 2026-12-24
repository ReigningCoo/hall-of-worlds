use std::collections::BTreeSet;

use super::*;
use crate::body::{FISH_HEAD, Fish, Layout, NONE as NO_PARTS, Parts};
use crate::clearance::{Footing, RoomMap, check_segment_by, has_footing_by, swims_in};
use crate::combat::{Body, in_reach};
use crate::creature::{CreatureKind, Size};
use crate::dungeon::Cell;
use crate::movement::{Step, mob_can_stand_by, mob_step_by, mob_step_sized_by};
use crate::pathfinding::DistanceMap;

/// A room of floor 9 × 3, walled round, with the columns at `cells`' x set
/// to their cell.
fn room(cells: &[(i64, Cell)]) -> Level {
    let mut level = Level::new(0, 0, 11, 5);
    for x in 1..10 {
        for y in 1..4 {
            level.set(x, y, Cell::Floor);
        }
    }
    for &(x, cell) in cells {
        for y in 1..4 {
            level.set(x, y, cell);
        }
    }
    level
}

/// Floor at both ends, a band of water between: shallows, deep water,
/// murky water, deep water, shallows (x 3 to 7).
fn river() -> Level {
    room(&[
        (3, Cell::Shallows),
        (4, Cell::Water),
        (5, Cell::MurkyWater),
        (6, Cell::Water),
        (7, Cell::Shallows),
    ])
}

fn east(level: &Level, footing: Footing, from: (i64, i64)) -> Option<(i64, i64)> {
    mob_step_by(level, footing, from, Step::new(1, 0).unwrap())
}

fn west(level: &Level, footing: Footing, from: (i64, i64)) -> Option<(i64, i64)> {
    mob_step_by(level, footing, from, Step::new(-1, 0).unwrap())
}

#[test]
fn swimmers_stand_only_in_water() {
    let level = room(&[
        (2, Cell::Shallows),
        (3, Cell::Water),
        (4, Cell::MurkyWater),
        (5, Cell::Mud),
        (6, Cell::Lava),
        (7, Cell::Hole),
        (8, Cell::Ice),
    ]);
    let wanted = [
        (1, false),
        (2, true),
        (3, true),
        (4, true),
        (5, false),
        (6, false),
        (7, false),
        (8, false),
        (9, false),
    ];
    for (x, wet) in wanted {
        assert_eq!(swims_in(&level, x, 2), wet, "x {x}");
        assert_eq!(has_footing_by(&level, Footing::Aquatic, x, 2), wet, "x {x}");
        assert_eq!(
            mob_can_stand_by(&level, Footing::Aquatic, x, 2),
            wet,
            "x {x}"
        );
    }
    // Walls are never water.
    assert!(!swims_in(&level, 0, 0));
}

#[test]
fn swimmers_stay_in_water() {
    let level = river();
    // Along the river and back, never out on either bank.
    assert_eq!(east(&level, Footing::Aquatic, (3, 2)), Some((4, 2)));
    assert_eq!(east(&level, Footing::Aquatic, (6, 2)), Some((7, 2)));
    assert_eq!(east(&level, Footing::Aquatic, (7, 2)), None);
    assert_eq!(west(&level, Footing::Aquatic, (3, 2)), None);
    // Nor through the bank's wall, nor jumping out.
    let mob_step = |from, dx, dy| {
        mob_step_sized_by(
            &level,
            Size::Large,
            Footing::Aquatic,
            from,
            Step::new(dx, dy).unwrap(),
        )
    };
    assert_eq!(mob_step((5, 1), 0, -1), None);
    assert_eq!(mob_step((7, 2), 1, 0), None);
    assert!(mob_step((4, 2), 1, 0).is_some());
}

#[test]
fn swimmers_never_jump_out_or_over_land() {
    // Two pools with one cell of floor between: a fish can't cross it.
    let level = room(&[(3, Cell::Water), (5, Cell::Water)]);
    assert_eq!(east(&level, Footing::Aquatic, (3, 2)), None);
    let (from, to) = (Spot::middle_of((3, 2)), Spot::middle_of((5, 2)));
    assert!(check_segment_by(&level, Size::Small, Footing::Aquatic, from, to).is_none());
    // Nor jumps a fence standing in the water.
    let fenced = room(&[(3, Cell::Water), (4, Cell::Fence), (5, Cell::Water)]);
    assert_eq!(east(&fenced, Footing::Aquatic, (3, 2)), None);
    let (from, to) = (Spot::middle_of((3, 2)), Spot::middle_of((5, 2)));
    assert!(check_segment_by(&fenced, Size::Small, Footing::Aquatic, from, to).is_none());
    // But swims a straight segment along the water.
    let level = river();
    let (from, to) = (Spot::middle_of((3, 2)), Spot::middle_of((7, 2)));
    let swum = check_segment_by(&level, Size::Small, Footing::Aquatic, from, to);
    assert_eq!(swum.map(|passage| passage.jumped), Some(None));
}

#[test]
fn walkers_never_enter_deep_water() {
    let level = river();
    // A walker wades into the shallows, but no further: two cells of deep
    // water are too wide to jump, and it can't stand in one.
    assert_eq!(east(&level, Footing::Walks, (2, 2)), Some((3, 2)));
    assert_eq!(east(&level, Footing::Walks, (3, 2)), None);
    for x in 4..=6 {
        assert!(!has_footing_by(&level, Footing::Walks, x, 2));
        assert!(!mob_can_stand_by(&level, Footing::Walks, x, 2));
    }
    let (from, to) = (Spot::middle_of((3, 2)), Spot::middle_of((5, 2)));
    assert!(check_segment_by(&level, Size::Small, Footing::Walks, from, to).is_none());
}

#[test]
fn swimmers_routes_keep_to_the_water() {
    let level = river();
    let map = DistanceMap::sized_avoiding_by(
        &level,
        (Size::Small, Footing::Aquatic),
        (5, 2),
        &BTreeSet::new(),
    );
    for x in 1..10 {
        for y in 1..4 {
            let reached = map.cost((x, y)).is_some();
            assert_eq!(reached, swims_in(&level, x, y), "({x}, {y})");
        }
    }
    let room = RoomMap::new_by(&level, Size::Medium, Footing::Aquatic);
    assert!(room.has_room(4, 2) && room.has_room(3, 2));
    assert!(!room.has_room(2, 2) && !room.has_room(8, 2));
}

#[test]
fn swimmers_bite_only_those_in_the_water() {
    let level = river();
    let body = |x: i64| Body::on(None, Spot::middle_of((x, 2)), Size::Medium);
    let fish = body(4).swimming(true);
    // Wading next to it: bitten, and can strike back.
    assert!(in_reach(&level, &fish, 0, &body(3)));
    assert!(in_reach(&level, &body(3), 0, &fish));
    // On the bank beside the shallows a fish there can't reach, nor be reached.
    let shallows_fish = body(3).swimming(true);
    assert!(!in_reach(&level, &shallows_fish, 0, &body(2)));
    assert!(!in_reach(&level, &body(2), 0, &shallows_fish));
    // Anyone else on the bank fights as ever.
    assert!(in_reach(&level, &body(1), 0, &body(2)));
    assert!(in_water(&level, Spot::middle_of((3, 2))));
    assert!(!in_water(&level, Spot::middle_of((2, 2))));
}

#[test]
fn only_fish_eels_and_sharks_swim() {
    use CreatureKind::{Eel, Fish as AFish, Shark};
    for kind in CreatureKind::ALL {
        let fish = matches!(kind, AFish | Eel | Shark);
        assert_eq!(swims(kind), fish, "{kind:?}");
        let aquatic = crate::mob::kind_footing(kind) == Footing::Aquatic;
        assert_eq!(aquatic, fish, "{kind:?}");
    }
}

/// A plain fish half a metre long, as the shoals' (`body::beasts::fishes`).
const SAMPLE: Fish = Fish {
    body: 380,
    girth: (40, 85),
    hover: 60,
    head: (110, 0, &FISH_HEAD),
};

#[test]
fn a_fish_is_level_finned_and_limbless() {
    let parts = Parts {
        fins: true,
        slither: true,
        ..NO_PARTS
    };
    let layout: Layout = SAMPLE.layout(parts);
    assert_eq!(layout.limbs().count(), 0);
    assert_eq!(layout.spine.pitch, 90);
    // Held off the bed, as deep above the spine as below, thickest ahead of
    // its middle and slender at the tail.
    let rings = &layout.spine.rings;
    let thickest = (0..rings.len()).max_by_key(|&at| rings[at].back).unwrap();
    assert!(thickest > rings.len() / 2);
    assert!(rings[0].back * 3 < rings[thickest].back);
    for ring in rings {
        assert_eq!(ring.belly, ring.back);
        assert!(ring.half < ring.back, "narrower than deep");
    }
    let bottom = layout.spine.base[1] - rings[thickest].belly;
    assert_eq!(bottom, SAMPLE.hover);
    assert!(layout.head.length > 0 && layout.head.shape.is_some());
}

#[test]
fn a_fish_can_be_struck_on_its_forebody_flanks_and_head() {
    use crate::hit_location::{PartKind, parts_of};
    let layout = SAMPLE.layout(Parts {
        fins: true,
        slither: true,
        ..NO_PARTS
    });
    let parts = parts_of(&layout);
    for kind in [PartKind::Chest, PartKind::Flank, PartKind::Head] {
        assert!(parts.iter().any(|part| part.kind == kind), "{kind:?}");
    }
    assert!(parts.iter().all(|part| part.high > part.low));
}

#[test]
fn a_swan_walks_and_swims_on_the_water_alike() {
    let level = river();
    let footing = crate::mob::kind_footing(CreatureKind::MuteSwan);
    assert_eq!(footing, Footing::Swims);
    assert!(paddles(CreatureKind::MuteSwan) && !swims(CreatureKind::MuteSwan));
    // From one bank to the other, a cell at a time, and back.
    for x in 1..9 {
        assert_eq!(east(&level, footing, (x, 2)), Some((x + 1, 2)));
        assert_eq!(west(&level, footing, (x + 1, 2)), Some((x, 2)));
    }
    // Never lava.
    let lava = room(&[(4, Cell::Lava), (5, Cell::Lava)]);
    assert_eq!(east(&lava, footing, (3, 2)), None);
}
