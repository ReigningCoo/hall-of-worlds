use super::super::super::grid::Reach;
use super::*;
use crate::rng::Seed;

const SIZE: i64 = 24;
/// As `Plan::dug` keeps a mouth's level's passages.
const BOUNDS: (i64, i64, i64, i64) = (1 + BORDER, 1, SIZE - 2 - BORDER, SIZE - 2 - BORDER);

/// A level of rock with a cave of one cell and its mouths dug, where you
/// arrive and the mouths.
fn dug(seed: u64, clear: bool) -> (Level, (i64, i64), Vec<Mouth>) {
    let mut level = Level::new(0, 0, SIZE, SIZE);
    let cave = Cave {
        x: 8,
        y: 8,
        rx: 1,
        ry: 1,
    };
    level.set(cave.x, cave.y, Cell::Floor);
    let mut rng = Seed::new(seed).rng();
    let (arrival, mouths) = dig_mouths(&mut level, &mut rng, &[cave], BOUNDS, clear);
    (level, arrival, mouths)
}

/// Every mouth's passage starts where it can be dug from and gets to the
/// cave, and mouths that always did are just as they were.
#[test]
fn every_mouth_has_its_passage() {
    let mut moved = 0;
    for seed in 0..1000 {
        let (level, arrival, mouths) = dug(seed, true);
        let mut reach = Reach::new(&level);
        reach.spread(&level, &[arrival]);
        assert!(reach.is(8, 8), "seed {seed}: no way in");
        let cornered = |mouth: &Mouth| {
            let (x, y) = mouth.passage[0];
            // The west's too, out of bounds on its own side.
            !(BOUNDS.0..=BOUNDS.2).contains(&x) && y > BOUNDS.3
        };
        assert!(!mouths.iter().any(cornered), "seed {seed}");
        let (before, _, old) = dug(seed, false);
        if old.iter().any(cornered) {
            moved += 1;
        } else {
            assert_eq!(level, before, "seed {seed}");
        }
    }
    assert!(moved > 0, "no mouth in the furthest corner");
}
