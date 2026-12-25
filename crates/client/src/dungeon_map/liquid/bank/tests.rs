use shared::dungeon::Cell;

use super::super::outline_at;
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

/// The sides of a bank face the liquid squarely wherever the shore is moved
/// to, so their pictures aren't stretched and none is drawn from behind.
#[test]
fn sides_face_the_liquid() {
    const QUARTERS: [(f32, f32); 4] = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)];
    let run = |a: Point, b: Point| (Vec2::from(b) - Vec2::from(a)).normalize();
    let levels = [
        ("steps", land(|x, y| y >= -x.div_euclid(2))),
        ("pond", land(|x, y| x * x + y * y <= 10)),
        ("moat", land(|x, y| (2..=4).contains(&x.abs().max(y.abs())))),
    ];
    for (name, level) in &levels {
        let cells = (-6..=6).flat_map(|y| (-6..=6).map(move |x| (x, y)));
        for cell in cells.filter(|&(x, y)| level.cell(x, y).looks_liquid()) {
            let Some(bank) = Bank::of(level, cell) else {
                continue;
            };
            for quarter in QUARTERS {
                let outline = outline_at(level, cell, quarter).unwrap();
                let before = outline.rings();
                let after = bank.smooth(quarter, outline.rings());
                for i in 1..after.shore.len() {
                    let place = format!("{name} {cell:?} {quarter:?} {i}");
                    // A straight shore was one piece before it was cut up.
                    let was = i.min(before.shore.len() - 1);
                    let old = (before.shore[was - 1], before.shore[was]);
                    let old_facing = Vec2::from(outline.inwards(old)).normalize();
                    let liquid = Vec2::from(before.liquid[was - 1]) - Vec2::from(old.0);
                    assert!(old_facing.dot(liquid) > 0.0, "{place}");

                    let piece = (after.shore[i - 1], after.shore[i]);
                    let facing = Vec2::from(outline.inwards(piece)).normalize();
                    let across = facing.dot(run(piece.0, piece.1));
                    assert!(across.abs() < 0.001, "{place}: {across}");
                    // At a tight corner a piece turns by about a right angle.
                    let turned = facing.dot(old_facing);
                    assert!(turned > -0.15, "{place}: {turned}");
                }
            }
        }
    }
}
