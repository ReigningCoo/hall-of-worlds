//! A mob cornered: no step it may take leaves it further from a threat.

use shared::creature::CreatureKind;
use shared::dungeon::{Cell, Level};
use shared::movement::Step;
use std::collections::BTreeSet;

use super::super::tests::{beside_a_mob, the_mob};
use super::{is_cornered, steps_away};

/// A floor of cells from -5 to 5 each way, walled round.
pub(in super::super) fn open_floor() -> Level {
    let mut level = Level::new(-6, -6, 13, 13);
    for y in -5..=5 {
        for x in -5..=5 {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

#[test]
fn in_the_open_the_furthest_step_away_comes_first() {
    let test = beside_a_mob(CreatureKind::Chicken, 4);
    let mut mob = the_mob(&test);
    mob.put((0, 0));
    let level = open_floor();
    let steps = steps_away(&mob, &level, (-1, 0), &BTreeSet::new());
    // A diagonal back first (by straight distance the furthest), then
    // straight back, then sideways: nothing nearer.
    assert_eq!(steps[0].dx(), 1);
    assert_ne!(steps[0].dy(), 0);
    assert_eq!(steps[2], Step::new(1, 0).unwrap());
    assert_eq!(steps.len(), 5);
    assert!(!is_cornered(&mob, &level, (-1, 0), &BTreeSet::new()));
}

#[test]
fn a_mob_in_a_corner_with_its_threat_before_it_is_cornered() {
    let test = beside_a_mob(CreatureKind::Chicken, 4);
    let mut mob = the_mob(&test);
    mob.put((5, 5));
    let level = open_floor();
    assert!(is_cornered(&mob, &level, (4, 4), &BTreeSet::new()));
    // Along the wall, one step still takes it further from one beside it.
    assert!(!is_cornered(&mob, &level, (4, 5), &BTreeSet::new()));
}

#[test]
fn others_standing_round_it_corner_it_too() {
    let test = beside_a_mob(CreatureKind::Chicken, 4);
    let mut mob = the_mob(&test);
    mob.put((0, 0));
    let level = open_floor();
    let taken = BTreeSet::from([(1, -1), (1, 0), (1, 1), (0, -1), (0, 1)]);
    assert!(is_cornered(&mob, &level, (-1, 0), &taken));
}
