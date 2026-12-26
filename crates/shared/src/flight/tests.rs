use super::*;
use crate::clearance::{Footing, check_segment_by, has_footing_by};
use crate::creature::Size;
use crate::door::Swing;
use crate::dungeon::{Cell, Level};
use crate::movement::{Step, mob_step_by, mob_step_sized_by};
use crate::spot::Spot;

/// A room of floor 7 × 3, walled round, with the columns at `cells`' x set
/// to their cell.
fn room(cells: &[(i64, Cell)]) -> Level {
    let mut level = Level::new(0, 0, 9, 5);
    for x in 1..8 {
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

fn step_east(level: &Level, footing: Footing, from: (i64, i64)) -> Option<(i64, i64)> {
    mob_step_by(level, footing, from, Step::new(1, 0).unwrap())
}

#[test]
fn flyers_cross_water_and_holes_where_walkers_cannot_stop() {
    for cell in [Cell::Water, Cell::Hole, Cell::Lava, Cell::Fence] {
        let level = room(&[(4, cell), (5, cell)]);
        // Two cells wide: a walker can't jump it, a flyer goes over one by one.
        assert_eq!(step_east(&level, Footing::Walks, (3, 2)), None, "{cell:?}");
        assert_eq!(step_east(&level, Footing::Flies, (3, 2)), Some((4, 2)));
        assert_eq!(step_east(&level, Footing::Flies, (4, 2)), Some((5, 2)));
        assert_eq!(step_east(&level, Footing::Flies, (5, 2)), Some((6, 2)));
        assert!(has_footing_by(&level, Footing::Flies, 4, 2));
        assert!(!has_footing_by(&level, Footing::Walks, 4, 2) || cell == Cell::Fence);
    }
}

#[test]
fn flyers_cross_wide_water_in_one_segment() {
    let level = room(&[(3, Cell::Water), (4, Cell::Water), (5, Cell::Water)]);
    let (from, to) = (Spot::middle_of((2, 2)), Spot::middle_of((6, 2)));
    assert!(check_segment_by(&level, Size::Small, Footing::Walks, from, to).is_none());
    let flown = check_segment_by(&level, Size::Small, Footing::Flies, from, to);
    assert_eq!(flown.map(|passage| passage.jumped), Some(None));
}

#[test]
fn flyers_go_over_fence_bars() {
    let level = room(&[(4, Cell::Fence)]);
    let (from, to) = (Spot::middle_of((3, 2)), Spot::middle_of((5, 2)));
    let walked = check_segment_by(&level, Size::Small, Footing::Walks, from, to);
    assert_eq!(walked.map(|passage| passage.jumped), Some(Some((4, 2))));
    let flown = check_segment_by(&level, Size::Small, Footing::Flies, from, to);
    assert_eq!(flown.map(|passage| passage.jumped), Some(None));
}

#[test]
fn walls_and_closed_doors_still_stop_flyers() {
    let mut level = room(&[(4, Cell::Wall)]);
    assert_eq!(step_east(&level, Footing::Flies, (3, 2)), None);
    let (from, to) = (Spot::middle_of((3, 2)), Spot::middle_of((5, 2)));
    assert!(check_segment_by(&level, Size::Small, Footing::Flies, from, to).is_none());
    // A closed door in a wall.
    level.set(4, 2, Cell::Door);
    level.set_swing(4, 2, Swing::Closed);
    assert_eq!(step_east(&level, Footing::Flies, (3, 2)), None);
    let big = mob_step_sized_by(
        &level,
        Size::Large,
        Footing::Flies,
        (3, 2),
        Step::new(1, 0).unwrap(),
    );
    assert_eq!(big, None);
    // Locked too.
    level.set_locked(4, 2, true);
    assert_eq!(step_east(&level, Footing::Flies, (3, 2)), None);
}

#[test]
fn pigeons_wild_birds_and_bats_fly_among_kinds() {
    use CreatureKind as K;
    let flying: Vec<CreatureKind> = CreatureKind::ALL
        .into_iter()
        .filter(|k| flies(*k))
        .collect();
    assert_eq!(
        flying,
        [
            K::Bat,
            K::Crow,
            K::Dragon,
            K::Eagle,
            K::Hawk,
            K::Owl,
            K::Pigeon,
            K::Raven,
            K::Vulture,
            K::Wyvern
        ]
    );
    assert_eq!(
        crate::mob::kind_footing(CreatureKind::Pigeon),
        Footing::Flies
    );
    assert_eq!(
        crate::mob::kind_footing(CreatureKind::FloatingEye),
        Footing::Flies
    );
    assert_eq!(
        crate::mob::kind_footing(CreatureKind::Chicken),
        Footing::Walks
    );
    assert_eq!(
        crate::mob::kind_footing(CreatureKind::Birdfolk),
        Footing::Walks
    );
}

fn now(moved: bool, fighting: bool, still_for: u64, can_land: bool) -> Aloft {
    Aloft {
        moved,
        fighting,
        still_for,
        since: 0,
        can_land,
    }
}

#[test]
fn flyers_land_to_rest_only_where_they_can() {
    let high = Flight::High;
    assert_eq!(high.next(now(false, false, 10, true)), Flight::High);
    assert_eq!(
        high.next(now(false, false, LAND_AFTER_TICKS, true)),
        Flight::Landed
    );
    // Over water it stays up.
    assert_eq!(high.next(now(false, false, 10_000, false)), Flight::High);
    // Landed it stays down while still, and takes off when it moves.
    assert_eq!(
        Flight::Landed.next(now(false, false, 1, true)),
        Flight::Landed
    );
    assert_eq!(Flight::Landed.next(now(true, false, 0, true)), Flight::High);
}

#[test]
fn flyers_come_low_to_fight() {
    assert_eq!(Flight::High.next(now(true, true, 0, false)), Flight::Low);
    assert_eq!(Flight::Landed.next(now(true, true, 0, true)), Flight::Low);
    assert_eq!(Flight::Low.next(now(true, false, 0, true)), Flight::High);
}

#[test]
fn blows_reach_only_low_or_landed_flyers() {
    assert!(melee_reaches(None));
    assert!(melee_reaches(Some(Flight::Landed)));
    assert!(melee_reaches(Some(Flight::Low)));
    assert!(!melee_reaches(Some(Flight::High)));
}
