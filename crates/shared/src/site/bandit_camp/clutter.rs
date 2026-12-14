//! Crates and sacks lying about a camp: each on open ground with nothing but
//! ground round it, kept off the fire's ring and the way in, so nothing is
//! ever shut off.

use super::FIRE_CLEAR;
use crate::door::Side;
use crate::dungeon::{Cell, Level};
use crate::furniture::{Crates, Furniture, Material, Piece, Sacks, Wood};
use crate::rng::Rng;

/// Places tried for each pile.
const TRIES: u32 = 16;

/// Sets `piles` piles of crates or sacks about the level, where they fit.
pub(super) fn scatter(
    level: &mut Level,
    rng: &mut Rng,
    piles: i64,
    fire: (i64, i64),
    entrance: (i64, i64),
) {
    let (_, _, width, height) = level.bounds();
    for _ in 0..piles {
        let spot = (0..TRIES).find_map(|_| {
            let at = (
                rng.range_u64(1, width as u64 - 1) as i64,
                rng.range_u64(1, height as u64 - 1) as i64,
            );
            fits(level, at, fire, entrance).then_some(at)
        });
        let Some(at) = spot else {
            continue;
        };
        let furniture = if rng.range_u64(0, 100) < 55 {
            Furniture::Crates {
                crates: Crates::ALL[rng.range_u64(0, Crates::ALL.len() as u64) as usize],
            }
        } else {
            Furniture::Sacks {
                sacks: Sacks::ALL[rng.range_u64(0, Sacks::ALL.len() as u64) as usize],
            }
        };
        let facing =
            [Side::North, Side::East, Side::South, Side::West][rng.range_u64(0, 4) as usize];
        level.place_furniture(Piece {
            at,
            size: (1, 1),
            facing,
            material: Material::Wood(Wood::Pine),
            furniture,
        });
    }
}

/// Whether a pile may go at `at`: it and every cell round it bare ground with
/// no furniture, off the fire's ring and two cells from the way in.
fn fits(level: &Level, at: (i64, i64), fire: (i64, i64), entrance: (i64, i64)) -> bool {
    let near = |a: (i64, i64), b: (i64, i64), reach: i64| {
        (a.0 - b.0).abs() <= reach && (a.1 - b.1).abs() <= reach
    };
    if near(at, fire, FIRE_CLEAR + 1) || near(at, entrance, 2) {
        return false;
    }
    (-1..=1).all(|dy| {
        (-1..=1).all(|dx| {
            let (x, y) = (at.0 + dx, at.1 + dy);
            level.contains(x, y)
                && level.cell(x, y) == Cell::Ground
                && level.furniture_at(x, y).is_none()
        })
    })
}
