use super::*;
use crate::creature::Acuity;
use crate::door::Swing;
use crate::dungeon::{Cell, Level};
use crate::rng::Seed;
use crate::spot::Spot;

/// An open room 30 × 3 cells, its middle row y = 1.
fn room() -> Level {
    let mut level = Level::new(0, 0, 30, 3);
    for x in 0..30 {
        for y in 0..3 {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

fn at(x: i64) -> Spot {
    Spot::middle_of((x, 1))
}

fn hearer(x: i64, hearing: Acuity) -> Hearer {
    Hearer {
        at: at(x),
        hearing,
        seed: Seed::new(7),
    }
}

#[test]
fn full_beside_it_falling_evenly_to_nothing_at_the_reach() {
    let level = room();
    let blow = Noise::new(Source::Blow, at(0));
    let share = |x| heard_share(&level, &blow, &hearer(x, Acuity::Normal));
    assert_eq!(share(0), 1000);
    assert_eq!(share(2), 750);
    assert_eq!(share(4), 500);
    assert_eq!(share(8), 0);
    assert_eq!(share(20), 0);
}

#[test]
fn keen_ears_hear_it_louder_and_deaf_ones_not_at_all() {
    let level = room();
    let blow = Noise::new(Source::Blow, at(0));
    let share = |hearing| heard_share(&level, &blow, &hearer(4, hearing));
    assert_eq!(share(Acuity::None), 0);
    assert_eq!(share(Acuity::Poor), 0);
    assert!(share(Acuity::Keen) > share(Acuity::Normal));
}

#[test]
fn walls_and_doors_quieten_it() {
    let mut level = room();
    let blow = Noise::new(Source::Blow, at(0));
    let open = heard_share(&level, &blow, &hearer(2, Acuity::Normal));
    level.set(1, 1, Cell::Door);
    level.set_swing(1, 1, Swing::Closed);
    let door = heard_share(&level, &blow, &hearer(2, Acuity::Normal));
    assert!(door < open);
    let mut level = room();
    level.set(1, 1, Cell::Wall);
    let wall = heard_share(&level, &blow, &hearer(2, Acuity::Normal));
    assert!(wall < door);
    assert!(wall > 0);
}

#[test]
fn the_same_every_time() {
    let level = room();
    let blow = Noise::new(Source::Blow, at(0));
    let first = heard_share(&level, &blow, &hearer(5, Acuity::Normal));
    for _ in 0..5 {
        assert_eq!(
            heard_share(&level, &blow, &hearer(5, Acuity::Normal)),
            first
        );
    }
}
