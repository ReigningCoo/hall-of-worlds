//! Who breathes, and what the cone reaches.

use super::*;
use crate::combat::Body;
use crate::creature::{CreatureKind, Size};
use crate::dungeon::{Cell, Level};
use crate::facing::Heading;
use crate::id::Id;
use crate::spell::{Mixture, Outcome, Part, outcomes};
use crate::spot::{CELL_SPAN, Spot};

const DRAKE: CreatureKind = CreatureKind::Drake;

/// Open floor 21 cells square, round (0, 0).
fn open() -> Level {
    let mut level = Level::new(-10, -10, 21, 21);
    for y in -10..=10 {
        for x in -10..=10 {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

fn standing(cell: (i64, i64), size: Size) -> Body {
    Body::on(None, Spot::middle_of(cell), size)
}

/// A drake in the middle breathing at whoever stands on `cell`.
fn cone_at(cell: (i64, i64)) -> Cone {
    let drake = standing((0, 0), Size::Large);
    let aim = Aim::at(&drake, &standing(cell, Size::Medium)).unwrap();
    Cone::of(&drake, &aim, &breather(DRAKE).unwrap())
}

fn catches(cone: &Cone, level: &Level, cell: (i64, i64)) -> bool {
    cone.catches(level, &standing(cell, Size::Medium))
}

#[test]
fn half_of_drakes_breathe_and_each_kind_as_often() {
    let breaths: Vec<BreathKind> = (0..4000)
        .filter_map(|n| breath_of(DRAKE, Id::for_test(n), 0))
        .collect();
    assert!((1800..2200).contains(&breaths.len()), "{}", breaths.len());
    for kind in BreathKind::ALL {
        let of_kind = breaths.iter().filter(|&&one| one == kind).count();
        assert!((400..600).contains(&of_kind), "{kind:?}: {of_kind}");
    }
}

#[test]
fn a_creature_keeps_its_breath_and_others_have_none() {
    for n in 0..100 {
        let id = Id::for_test(n);
        assert_eq!(breath_of(DRAKE, id, 0), breath_of(DRAKE, id, 0));
        // A drake has the one head.
        assert_eq!(breath_of(DRAKE, id, 1), None);
        assert_eq!(breath_of(CreatureKind::Bear, id, 0), None);
    }
}

#[test]
fn each_breath_is_what_its_effects_make() {
    let made = |kind: BreathKind| -> Vec<Outcome> {
        let outcomes = outcomes(&kind.effects());
        outcomes.into_iter().map(|(outcome, _)| outcome).collect()
    };
    use crate::spell::Effect::{Fire, Poison, Water};
    assert_eq!(made(BreathKind::Fire), [Outcome::Part(Part::plain(Fire))]);
    assert_eq!(
        made(BreathKind::Cold),
        [
            Outcome::Part(Part::reversed(Fire)),
            Outcome::Part(Part::reversed(Water))
        ]
    );
    assert_eq!(made(BreathKind::Steam), [Outcome::Mixture(Mixture::Steam)]);
    assert_eq!(
        made(BreathKind::Poison),
        [Outcome::Part(Part::plain(Poison))]
    );
}

#[test]
fn the_cone_widens_ahead_and_reaches_only_so_far() {
    let level = open();
    let cone = cone_at((3, 0));
    for x in 1..=5 {
        assert!(catches(&cone, &level, (x, 0)), "{x} ahead");
    }
    assert!(!catches(&cone, &level, (6, 0)), "too far");
    assert!(!catches(&cone, &level, (-2, 0)), "behind");
    // A step aside is out of it near the mouth, two further off.
    assert!(!catches(&cone, &level, (2, 1)));
    assert!(catches(&cone, &level, (4, 1)));
    assert!(!catches(&cone, &level, (4, 2)));
}

#[test]
fn it_goes_where_it_was_aimed_whoever_moves() {
    let level = open();
    let drake = standing((0, 0), Size::Large);
    let aim = Aim::at(&drake, &standing((0, -3), Size::Medium)).unwrap();
    assert_eq!(aim.heading, Heading::NORTH);
    let cone = Cone::of(&drake, &aim, &breather(DRAKE).unwrap());
    assert!(catches(&cone, &level, (0, -3)));
    assert!(!catches(&cone, &level, (2, -3)));
}

#[test]
fn walls_stop_it() {
    let mut level = open();
    for y in -3..=3 {
        level.set(3, y, Cell::Wall);
    }
    let cone = cone_at((2, 0));
    assert!(catches(&cone, &level, (2, 0)));
    assert!(!catches(&cone, &level, (4, 0)));
    let cells = cone.cells(&level, None);
    assert!(cells.contains(&(2, 0)));
    assert!(cells.iter().all(|cell| cell.0 <= 3), "{cells:?}");
    let ends = cone.ends(&level);
    assert_eq!(ends.len(), ENDS);
    assert!(ends.iter().all(|end| end.x <= 3 * CELL_SPAN));
}

#[test]
fn from_the_air_it_slopes_down() {
    let level = open();
    let mut drake = standing((0, 0), Size::Large);
    drake.height = 3 * CELL_SPAN as i32;
    let below = standing((2, 0), Size::Medium);
    let aim = Aim::at(&drake, &below).unwrap();
    assert!(aim.way.z < 0);
    let cone = Cone::of(&drake, &aim, &breather(DRAKE).unwrap());
    assert!(cone.catches(&level, &below));
    // Under it but far along the ground: over their head.
    assert!(!catches(&cone, &level, (5, 0)));
    // Straight down is a way too.
    let under = Way::towards(
        &cone.mouth,
        &Body {
            at: cone.mouth.at,
            ..below
        },
    )
    .unwrap();
    assert_eq!((under.x, under.y, under.flat()), (0, 0, 0));
}

#[test]
fn there_is_time_to_walk_out_of_it() {
    // At 4 cells a second (`energy::NORMAL_SPEED`), against the cone's half
    // width at its far end.
    let cells = 4 * WIND_UP_TICKS / 20;
    assert!(cells >= 5);
    const { assert!(WAIT_TICKS > WIND_UP_TICKS + RECOVER_TICKS) };
}
