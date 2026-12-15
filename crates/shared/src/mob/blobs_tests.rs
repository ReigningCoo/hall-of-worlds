use super::*;
use crate::clearance::{Footing, check_segment, check_segment_by};
use crate::combat::{DamageType, Struck};
use crate::creature::{CreatureKind, Size};
use crate::door::Swing;
use crate::dungeon::{Cell, Level};
use crate::hit_location::PartKind;
use crate::movement::{Step, mob_step_sized, mob_step_sized_by};
use crate::pathfinding::DistanceMap;
use crate::spot::Spot;
use crate::vitals::Points;
use std::collections::BTreeSet;

fn struck(damage: DamageType) -> Option<Struck> {
    Some(Struck {
        part: PartKind::Mass,
        side: None,
        damage,
    })
}

const HURT: Points = Points::whole(5);

#[test]
fn only_cuts_split() {
    for kind in [CreatureKind::Ooze, CreatureKind::Slime] {
        let size = kind.def().size;
        let cut = split_size(kind, size, struck(DamageType::Cut), HURT);
        assert_eq!(cut, Some(size.stepped(-1)), "{kind:?}");
        for damage in [DamageType::Stab, DamageType::Blunt] {
            assert_eq!(split_size(kind, size, struck(damage), HURT), None);
        }
        // Spells and poisons strike nowhere; a cut doing no harm splits
        // nothing.
        assert_eq!(split_size(kind, size, None, HURT), None);
        let none = split_size(kind, size, struck(DamageType::Cut), Points::ZERO);
        assert_eq!(none, None);
    }
    // Nothing else splits, however it is cut.
    let wolf = CreatureKind::Wolf;
    let cut = split_size(wolf, Size::Medium, struck(DamageType::Cut), HURT);
    assert_eq!(cut, None);
}

#[test]
fn halves_are_a_size_smaller_with_55_percent() {
    let kind = CreatureKind::Ooze;
    let cut = struck(DamageType::Cut);
    assert_eq!(split_size(kind, Size::Medium, cut, HURT), Some(Size::Small));
    assert_eq!(split_size(kind, Size::Small, cut, HURT), Some(Size::Tiny));
    assert_eq!(half_health(Points(40_000)), Points(22_000));
    // Rounded once, to the nearest thousandth.
    assert_eq!(half_health(Points(1)), Points(1));
    assert_eq!(half_health(Points(9)), Points(5));
    assert_eq!(half_health(Points::ZERO), Points::ZERO);
}

#[test]
fn tiny_never_splits() {
    for kind in [CreatureKind::Ooze, CreatureKind::Slime] {
        let cut = split_size(kind, Size::Tiny, struck(DamageType::Cut), HURT);
        assert_eq!(cut, None);
    }
}

/// A wall running north–south at `x = 0` across a room, a locked door in it
/// at `(0, 0)`.
fn locked_door() -> Level {
    let mut level = Level::new(-4, -4, 9, 9);
    for y in -3..=3 {
        for x in -3..=3 {
            level.set(x, y, if x == 0 { Cell::Wall } else { Cell::Floor });
        }
    }
    level.set(0, 0, Cell::Door);
    level.set_swing(0, 0, Swing::Closed);
    level.set_locked(0, 0, true);
    level
}

#[test]
fn slimes_pass_a_locked_door_oozes_and_players_dont() {
    let level = locked_door();
    let east = Step::new(1, 0).unwrap();
    let slime = kind_footing(CreatureKind::Slime);
    let ooze = kind_footing(CreatureKind::Ooze);
    assert_eq!(slime, Footing::Seeps);
    assert_eq!(ooze, Footing::Walks);
    // Into the door's cell and out the other side, a step at a time.
    let into = mob_step_sized_by(&level, Size::Small, slime, (-1, 0), east);
    assert_eq!(into, Some(((0, 0), 1000)));
    let out = mob_step_sized_by(&level, Size::Small, slime, (0, 0), east);
    assert_eq!(out, Some(((1, 0), 1000)));
    assert_eq!(
        mob_step_sized_by(&level, Size::Medium, ooze, (-1, 0), east),
        None
    );
    assert_eq!(mob_step_sized(&level, Size::Small, (-1, 0), east), None);
    // Never through the wall beside it.
    let wall = mob_step_sized_by(&level, Size::Small, slime, (-1, 1), east);
    assert_eq!(wall, None);
    // As circles: a slime's under the door's leaf, even split bigger than
    // Medium; a player's (walking) and an ooze's stopped.
    let (from, to) = (Spot::middle_of((-1, 0)), Spot::middle_of((1, 0)));
    assert!(check_segment_by(&level, Size::Large, Footing::Seeps, from, to).is_some());
    assert!(check_segment(&level, Size::Medium, from, to).is_none());
    assert!(check_segment(&level, Size::Tiny, from, to).is_none());
    // Routes: a slime's go under the door, an ooze's nowhere.
    let goal = (2, 0);
    let none = BTreeSet::new();
    let slimes = DistanceMap::sized_avoiding_by(&level, (Size::Small, slime), goal, &none);
    assert!(slimes.cost((-2, 0)).is_some());
    let oozes = DistanceMap::sized_avoiding_by(&level, (Size::Medium, ooze), goal, &none);
    assert_eq!(oozes.cost((-2, 0)), None);
}
