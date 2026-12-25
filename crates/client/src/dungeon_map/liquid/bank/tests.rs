use shared::dungeon::Cell;

use super::*;

/// Grass, with water where `wet` says.
fn land(wet: impl Fn(i64, i64) -> bool) -> Level {
    let mut level = Level::new(-12, -12, 25, 25);
    for y in -12..=12 {
        for x in -12..=12 {
            let cell = if wet(x, y) { Cell::Water } else { Cell::Grass };
            level.set(x, y, cell);
        }
    }
    level
}

#[test]
fn a_straight_bank_only_wanders() {
    let level = land(|_, y| y >= 0);
    for x in -5..=5 {
        let bank = Bank::of(&level, (x, 0)).unwrap();
        for along in [-0.5, -0.2, 0.0, 0.3, 0.5] {
            let shift = bank.shift(Vec2::new(along, -0.25));
            assert!(shift.x.abs() < 0.001, "{shift}");
            assert!(shift.y.abs() <= WANDER / 0.5 + 0.001, "{shift}");
        }
    }
}

/// A bank going a cell north for every two east: the corner that juts into
/// the grass is cut back, and the one that bites into the water filled out.
#[test]
fn a_step_is_sloped() {
    let level = land(|x, y| y >= -x.div_euclid(2));
    let jutting = Bank::of(&level, (0, 0)).unwrap();
    // The round corner's middle, north-west of the cell's middle.
    let corner = jutting.shift(Vec2::splat(-0.177));
    assert!(corner.x + corner.y > 0.1, "{corner}");
    let filling = Bank::of(&level, (1, 0)).unwrap();
    let bite = filling.shift(Vec2::new(0.25, -0.25));
    assert!(bite.y < corner.y, "{bite}");
}

/// Two cells sharing an edge move a point on it alike.
#[test]
fn neighbours_agree() {
    let level = land(|x, y| y >= -x.div_euclid(3) && (x, y) != (2, 2));
    for y in -4..=4 {
        for x in -5..=5 {
            let [here, east] = [(x, y), (x + 1, y)].map(|cell| Bank::of(&level, cell));
            for along in [-0.25, 0.0, 0.25] {
                let shift = |bank: &Option<Bank>, side: f32| {
                    bank.as_ref()
                        .map_or(Vec2::ZERO, |bank| bank.shift(Vec2::new(side, along)))
                };
                let (a, b) = (shift(&here, 0.5), shift(&east, -0.5));
                assert!(a.distance(b) < 0.001, "({x}, {y}): {a} {b}");
            }
        }
    }
}

/// Narrow channels, and water by walls, are drawn as they are.
#[test]
fn channels_and_walls_keep_their_shores() {
    let channel = land(|_, y| y == 0);
    assert!(Bank::of(&channel, (0, 0)).is_none());
    let mut walled = land(|_, y| y >= 0);
    for x in -12..=12 {
        walled.set(x, -1, Cell::Wall);
    }
    // Shores a row further out may move, but not the one along the wall.
    if let Some(bank) = Bank::of(&walled, (0, 0)) {
        for along in [-0.5, -0.25, 0.0, 0.25, 0.5] {
            assert_eq!(bank.shift(Vec2::new(along, -0.25)), Vec2::ZERO);
        }
    }
}
