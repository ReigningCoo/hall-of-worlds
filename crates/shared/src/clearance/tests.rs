use super::*;
use crate::creature::Size;
use crate::door::{Side, Swing};
use crate::dungeon::{Cell, Level};
use crate::spot::Spot;
use crate::tree::TRUNK_JITTER;

/// A floor room from `(-r, -r)` to `(r, r)`, walled round.
fn room(r: i64) -> Level {
    let mut level = Level::new(-r - 1, -r - 1, 2 * r + 3, 2 * r + 3);
    for y in -r..=r {
        for x in -r..=r {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

fn m(x: i64, y: i64) -> Spot {
    Spot::middle_of((x, y))
}

fn squeeze(level: &Level, size: Size, from: Spot, to: Spot) -> Option<u32> {
    check_segment(level, size, from, to).map(|p| p.squeeze_per_mille)
}

#[test]
fn radii_by_size() {
    let radii = Size::ALL.map(Size::radius);
    assert_eq!(radii, [20, 60, 80, 120, 180, 240]);
    // Medium's base is 2/3 of a cell across, as tokens were drawn.
    assert_eq!(Size::Medium.radius() * 2 * 3, 2 * 240);
}

#[test]
fn squeezing_by_the_owners_rule() {
    assert_eq!(squeeze_per_mille(80, 80), Some(1000));
    assert_eq!(squeeze_per_mille(80, 500), Some(1000));
    assert_eq!(squeeze_per_mille(80, 40), Some(MOST_SQUEEZE_PER_MILLE));
    assert_eq!(squeeze_per_mille(80, 39), None);
    assert_eq!(squeeze_per_mille(120, 96), Some(1562));
}

#[test]
fn open_floor_is_free_for_everyone_who_fits() {
    let level = room(6);
    for size in [Size::Tiny, Size::Small, Size::Medium, Size::Large] {
        let passage = check_segment(&level, size, m(-2, -1), m(3, 2)).unwrap();
        assert_eq!(
            passage,
            Passage {
                squeeze_per_mille: 1000,
                jumped: None,
                flounders: false
            }
        );
    }
    // Walls round the room: no footing beyond it, and none into it.
    assert!(!segment_is_legal(&level, Size::Medium, m(0, 0), m(7, 0)));
}

#[test]
fn a_corridor_one_cell_wide() {
    let mut level = Level::new(-8, -1, 17, 3);
    for x in -7..=7 {
        level.set(x, 0, Cell::Floor);
    }
    let along = |size| squeeze(&level, size, m(-3, 0), m(3, 0));
    // The walls are thin bars through the middles of the cells either side:
    // 228 units of room each side of the middle, as drawn.
    assert_eq!(along(Size::Medium), Some(1000));
    assert_eq!(along(Size::Large), Some(1000));
    assert_eq!(along(Size::Huge), Some(1000));
    assert_eq!(along(Size::Giant), Some(1108));
    assert_eq!(
        segment_cost(&level, Size::Giant, m(-3, 0), m(3, 0)),
        Some(1595)
    );
    // Natural walls are wider at the foot: 192 units each side.
    level.set_natural_walls(true);
    let along = |size| squeeze(&level, size, m(-3, 0), m(3, 0));
    assert_eq!(along(Size::Huge), Some(1000));
    assert_eq!(along(Size::Giant), Some(1562));
}

/// A wall running north–south at `x = 0` across a room, a door in it at
/// `(0, 0)`.
fn doorway(swing: Swing) -> Level {
    let mut level = room(3);
    for y in -3..=3 {
        level.set(0, y, Cell::Wall);
    }
    level.set(0, 0, Cell::Door);
    level.set_swing(0, 0, swing);
    level
}

#[test]
fn through_a_door_by_size() {
    let level = doorway(Swing::Open(Side::East));
    let through = |size| squeeze(&level, size, m(-1, 0), m(1, 0));
    // The doorway is 192 units between its posts.
    assert_eq!(through(Size::Tiny), Some(1000));
    assert_eq!(through(Size::Small), Some(1000));
    assert_eq!(through(Size::Medium), Some(1000));
    // Large gets through slowly; Huge needs 0.75 cell and the doorway is 0.8.
    assert_eq!(through(Size::Large), Some(1562));
    assert_eq!(through(Size::Huge), Some(3515));
    assert_eq!(through(Size::Giant), None);
    // Broken doors leave the same frame; closed ones block.
    let broken = doorway(Swing::Broken(Side::West));
    assert_eq!(squeeze(&broken, Size::Large, m(-1, 0), m(1, 0)), Some(1562));
    let closed = doorway(Swing::Closed);
    assert_eq!(squeeze(&closed, Size::Tiny, m(-1, 0), m(1, 0)), None);
    // Into the post beside the doorway.
    assert!(!segment_is_legal(&level, Size::Medium, m(-1, 1), m(1, -1)));
}

#[test]
fn between_walls_touching_at_a_corner() {
    let mut level = room(3);
    level.set(1, 0, Cell::Wall);
    level.set(0, 1, Cell::Wall);
    // Neither joins the other, so each is drawn as a short post at its
    // middle, with a wide gap between them through the corner.
    let across = |size| squeeze(&level, size, m(0, 0), m(1, 1));
    assert_eq!(across(Size::Medium), Some(1000));
    assert_eq!(across(Size::Large), Some(1000));
    assert_eq!(across(Size::Huge), Some(1402));
    assert_eq!(across(Size::Giant), Some(2493));
    // Natural walls' wider feet leave less.
    level.set_natural_walls(true);
    let across = |size| squeeze(&level, size, m(0, 0), m(1, 1));
    assert_eq!(across(Size::Medium), Some(1000));
    assert_eq!(across(Size::Large), Some(1411));
    assert_eq!(across(Size::Huge), Some(3176));
    assert_eq!(across(Size::Giant), None);
    // Never into either wall's cell, though most of it is undrawn.
    assert!(!segment_is_legal(&level, Size::Tiny, m(0, 0), m(1, 0)));
}

#[test]
fn round_a_tree_trunk() {
    let mut level = room(3);
    level.set(1, 0, Cell::Tree);
    // The trunk stands off its cell's middle (`tree::trunk_spot`).
    let trunk = level.trunk_at(1, 0);
    let (dx, dy) = (trunk.x - m(1, 0).x, trunk.y - m(1, 0).y);
    assert!(dx.abs() <= TRUNK_JITTER && dy.abs() <= TRUNK_JITTER);
    let through = |side: i64| (m(0, 0).offset(0, dy + side), m(2, 0).offset(0, dy + side));
    let (a, b) = through(0);
    assert!(!segment_is_legal(&level, Size::Tiny, a, b));
    // Past it, 110 units to the roomier side: 80 units clear of the trunk.
    let (a, b) = through(if dy > 0 { -110 } else { 110 });
    assert_eq!(squeeze(&level, Size::Medium, a, b), Some(1000));
    assert_eq!(squeeze(&level, Size::Large, a, b), Some(2250));
    // A tree's cell has footing beside the trunk.
    let beside = trunk.offset(0, if dy > 0 { -70 } else { 70 });
    assert!(segment_is_legal(&level, Size::Tiny, m(0, 0), beside));
}

#[test]
fn between_two_trunks_side_by_side() {
    // However their trunks stand, a Medium creature gets between two trees
    // beside each other, at worst squeezed.
    let mut level = room(5);
    for x in -4..=3 {
        for x in [x, x + 1] {
            level.set(x, 0, Cell::Tree);
        }
        let (west, east) = (level.trunk_at(x, 0), level.trunk_at(x + 1, 0));
        let mid = (west.x + east.x) / 2;
        let (from, to) = (Spot::new(mid, m(0, -2).y), Spot::new(mid, m(0, 2).y));
        assert!(
            segment_is_legal(&level, Size::Medium, from, to),
            "between {x} and {}",
            x + 1
        );
        for x in [x, x + 1] {
            level.set(x, 0, Cell::Floor);
        }
    }
}

#[test]
fn fruit_trunks_stay_in_the_middle() {
    let level = room(3);
    assert_eq!(level.trunk_at(1, 0), m(1, 0), "not a wild tree");
}

#[test]
fn jumps_go_over_one_cell() {
    let mut level = room(4);
    level.set(1, 0, Cell::Water);
    let jump = check_segment(&level, Size::Medium, m(0, 0), m(2, 0)).unwrap();
    assert_eq!(jump.jumped, Some((1, 0)));
    assert!(!segment_is_legal(&level, Size::Medium, m(0, 0), m(1, 0)));
    // Diagonally, two cells: as far as a jump goes.
    level.set(1, 1, Cell::Hole);
    assert!(segment_is_legal(&level, Size::Medium, m(0, 0), m(2, 2)));
    // Not over two cells, and not further than the reach.
    level.set(2, 0, Cell::Lava);
    assert!(!segment_is_legal(&level, Size::Medium, m(0, 0), m(3, 0)));
    let mut wide = room(4);
    wide.set(0, 0, Cell::Water);
    assert!(segment_is_legal(
        &wide,
        Size::Tiny,
        m(-1, 0),
        m(1, 0).offset(100, 0)
    ));
    assert!(!segment_is_legal(&wide, Size::Tiny, m(-2, 0), m(2, 0)));
    // Along the water's edge is a walk.
    let edge = check_segment(&level, Size::Small, m(0, -1), m(3, -1)).unwrap();
    assert_eq!(edge.jumped, None);
}

#[test]
fn fences_are_thin_and_jumped() {
    let mut level = room(4);
    for y in -4..=4 {
        level.set(1, y, Cell::Fence);
    }
    level.set(1, 3, Cell::FieldGate);
    let jump = check_segment(&level, Size::Medium, m(0, 0), m(2, 0)).unwrap();
    assert_eq!(jump.jumped, Some((1, 0)));
    // Through the gate is a walk.
    let gate = check_segment(&level, Size::Medium, m(0, 3), m(2, 3)).unwrap();
    assert_eq!(
        gate,
        Passage {
            squeeze_per_mille: 1000,
            jumped: None,
            flounders: false
        }
    );
    // Standing in a fence's cell, beside the bar.
    assert!(segment_is_legal(
        &level,
        Size::Small,
        m(0, 0),
        m(1, 0).offset(-90, 0)
    ));
    // Walking along close beside it squeezes.
    let (a, b) = (m(1, -2).offset(-60, 0), m(1, 2).offset(-60, 0));
    assert_eq!(
        squeeze(&level, Size::Medium, a, b),
        Some(1000 * 6400 / (48 * 48))
    );
}

#[test]
fn sliding_along_a_wall() {
    let level = room(2);
    // Up and to the east into the north wall: slides east along it, its
    // middle stopped at the edge of the wall's cell, well clear of the wall.
    let end = slide(&level, Size::Medium, m(0, 1), m(2, -3));
    assert_eq!(end, Spot::new(m(2, 0).x, -600));
    // A legal move goes all the way, squeezing if it must.
    assert_eq!(slide(&level, Size::Medium, m(0, 0), m(1, 1)), m(1, 1));
    // No room where it starts: it stays.
    let door = doorway(Swing::Open(Side::North));
    assert_eq!(slide(&door, Size::Giant, m(0, 0), m(1, 0)), m(0, 0));
    // Never jumps.
    let mut pool = room(3);
    pool.set(1, 0, Cell::Water);
    let end = slide(&pool, Size::Medium, m(0, 0), m(2, 0));
    assert!(end.x < m(1, 0).x - 119, "{end:?}");
}

/// A Medium player hugging a wall walks along it freely: neither squeezed
/// nor pushed out from it (owner, 2026-11-14: the bug that walls blocked
/// their whole cell).
#[test]
fn walking_along_a_wall_is_free() {
    let level = room(3);
    // The north wall's cells end at y = -840; its bar is drawn 12 units
    // either side of their middles, at -960.
    let edge = -840;
    let along = |x| Spot::new(x, edge);
    assert_eq!(
        squeeze(&level, Size::Medium, along(-600), along(600)),
        Some(1000)
    );
    // Pushing north-east into it slides along the cell's edge, all the way.
    let end = slide(
        &level,
        Size::Medium,
        along(-600),
        Spot::new(-500, edge - 200),
    );
    assert_eq!(end, Spot::new(-500, edge));
    // And so on along it, never squeezed: the same from every spot.
    let mut at = along(-600);
    for _ in 0..12 {
        let next = slide(&level, Size::Medium, at, at.offset(100, -50));
        assert_eq!(next, at.offset(100, 0));
        at = next;
    }
    // A Large one's middle there is 108 units clear of the bar, short of its
    // 120: it squeezes a little, so its routes keep further off.
    assert_eq!(
        squeeze(&level, Size::Large, along(-600), along(600)),
        Some(1234)
    );
}

#[test]
fn room_maps_by_size() {
    let level = doorway(Swing::Open(Side::North));
    let medium = RoomMap::new(&level, Size::Medium);
    assert_eq!(medium.squeeze_at(0, 0), Some(1000));
    assert_eq!(medium.squeeze_at(-1, 0), Some(1000));
    assert!(!medium.has_room(0, 1));
    assert!(!medium.has_room(9, 9));
    let huge = RoomMap::new(&level, Size::Huge);
    assert_eq!(huge.squeeze_at(0, 0), Some(3515));
    assert!(!RoomMap::new(&level, Size::Giant).has_room(0, 0));
}

#[test]
fn blockers_of_cells() {
    let level = doorway(Swing::Open(Side::North));
    let mut out = Vec::new();
    cell_blockers(&level, 0, 0, &mut out);
    assert_eq!(out.len(), 2, "a door's frame: two posts");
    out.clear();
    // A wall joined north and south: a bar the length of its cell, 24 units
    // thick, and a stub across it no longer than it is thick.
    cell_blockers(&level, 0, 3, &mut out);
    let bar = |middle: Spot, (lx, ly), (hx, hy)| Blocker {
        shape: Shape::Box {
            low: middle.offset(lx, ly),
            high: middle.offset(hx, hy),
        },
        fence: None,
        door: false,
    };
    let middle = m(0, 3);
    assert_eq!(
        out,
        [
            bar(middle, (-12, -12), (12, 12)),
            bar(middle, (-12, -120), (12, 120))
        ]
    );
    // A closed door: a bar along its wall, the width of its cell.
    out.clear();
    let closed = doorway(Swing::Closed);
    cell_blockers(&closed, 0, 0, &mut out);
    let leaf = Blocker {
        door: true,
        ..bar(m(0, 0), (-12, -120), (12, 120))
    };
    assert_eq!(out, [leaf], "a slime seeps under the leaf");
    // A wall joined on one side only goes 0.6 of the way across its cell.
    let mut stub = room(2);
    stub.set(0, -3, Cell::Wall);
    stub.set(0, -2, Cell::Wall);
    out.clear();
    cell_blockers(&stub, 0, -2, &mut out);
    let middle = m(0, -2);
    assert_eq!(
        out,
        [
            bar(middle, (-12, -12), (12, 12)),
            bar(middle, (-12, -120), (12, 24))
        ]
    );
    // Natural walls are 48 units each side at the foot, and their ends that
    // much further.
    stub.set_natural_walls(true);
    out.clear();
    cell_blockers(&stub, 0, -2, &mut out);
    assert_eq!(
        out,
        [
            bar(middle, (-48, -48), (48, 48)),
            bar(middle, (-48, -120), (48, 60))
        ]
    );
}

#[test]
fn a_line_between_two_gaps_goes_over_them() {
    let mut level = room(4);
    for (x, y) in [(0, 1), (1, 1), (0, 2), (1, 2)] {
        level.set(x, y, Cell::Lava);
    }
    // Along the edge between two columns of lava, or all but along it.
    let along = |to: Spot| check_segment(&level, Size::Tiny, Spot::new(120, 119), to);
    assert_eq!(along(Spot::new(120, 600)), None);
    assert_eq!(along(Spot::new(121, 600)), None);
    assert_eq!(along(Spot::new(119, 600)), None);
    // Beside a column of floor it is still a walk, and over one row a jump.
    level.set(0, 1, Cell::Floor);
    level.set(0, 2, Cell::Floor);
    let beside = check_segment(&level, Size::Tiny, Spot::new(119, 119), Spot::new(119, 600));
    assert_eq!(beside.unwrap().jumped, None);
    for x in [0, 1] {
        level.set(x, 1, Cell::Lava);
        level.set(x, 2, Cell::Floor);
    }
    let over = check_segment(&level, Size::Tiny, Spot::new(120, 119), Spot::new(120, 480));
    assert_eq!(over.unwrap().jumped, Some((1, 1)));
}

#[test]
fn anyone_out_of_their_depth_gets_along_slowly() {
    let mut level = room(4);
    for x in -2..=2 {
        for y in -4..=4 {
            level.set(x, y, Cell::Water);
        }
    }
    let go = |from, to| check_segment(&level, Size::Medium, from, to);
    // From the middle of the water, on through it and out.
    let on = go(m(0, 0), m(1, 0)).unwrap();
    assert!(on.flounders && on.jumped.is_none());
    assert!(go(m(0, 0), m(0, 0).offset(3, -2)).unwrap().flounders);
    assert!(go(m(1, 0), m(3, 0)).unwrap().flounders);
    // Never in from the side, nor any room to stand there.
    assert_eq!(go(m(3, 0), m(2, 0)), None);
    assert_eq!(go(m(0, 0), m(0, 0)), None);
    // Nor on into lava or a hole.
    for other in [Cell::Lava, Cell::Hole] {
        level.set(1, 0, other);
        assert_eq!(check_segment(&level, Size::Medium, m(0, 0), m(1, 0)), None);
    }
}

/// Coming ashore is one move: a line over an islet and on into the water
/// would leave them on the islet, where the next piece of it is refused.
#[test]
fn nobody_out_of_their_depth_swims_over_an_islet() {
    let mut level = room(6);
    for x in -4..=4 {
        for y in -6..=6 {
            level.set(x, y, Cell::Water);
        }
    }
    level.set(2, 0, Cell::Floor);
    let go = |from, to| segment_is_legal(&level, Size::Medium, from, to);
    // To the shore behind the islet, and only as far as the water there.
    assert!(!go(m(0, 0), m(5, 0)));
    assert!(!go(m(0, 0), m(3, 0)));
    assert!(!go(m(3, 0), m(-5, 0)));
    // Onto the islet, past it, and along its edge.
    assert!(go(m(0, 0), m(2, 0)));
    assert!(go(m(0, 0), m(5, 2)));
    assert!(go(m(1, 0), m(2, 1)));
    // Some way on over the ground come out onto.
    assert!(go(m(0, 3), m(6, 3)));
}

#[test]
fn walks_pass_through_the_cells_between() {
    let passed = |from, to| {
        let cells = cells_passed(from, to).into_iter().map(Spot::cell);
        cells.collect::<Vec<_>>()
    };
    assert_eq!(passed(m(0, 0), m(2, 0)), [(1, 0)]);
    assert_eq!(passed(m(2, 0), m(0, 0)), [(1, 0)]);
    assert!(passed(m(0, 0), m(1, 0)).is_empty());
    // A diagonal through a corner only touches the cells beside it.
    assert!(passed(m(0, 0), m(1, 1)).is_empty());
    assert!(passed(m(0, 1), m(1, 0)).is_empty());
    // Going well through one on the way.
    assert_eq!(passed(m(0, 0).offset(60, 0), m(1, 1)), [(1, 0)]);
}
