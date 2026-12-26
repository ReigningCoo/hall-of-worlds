//! What a corpse's parts weigh, from the live animal's weight (first
//! guesses, whole grams): its meat in up to `MOST_CUTS` cuts, its hide, each
//! organ, fat and other part.

use super::Piece;
use super::item::DRAGON_SCALES;
use crate::livestock::{Class, YOUNG_YIELD_PERCENT};

/// A carcass's meat, in percent of the live weight: a mammal's dressed
/// carcass gives about 40%, a bird more.
const MAMMAL_MEAT_PERCENT: u32 = 40;
const BIRD_MEAT_PERCENT: u32 = 60;
/// Meat comes in cuts of about this much, at most `MOST_CUTS` of them.
const CUT_GRAMS: u32 = 5_000;
pub(super) const MOST_CUTS: u32 = 8;
/// A stone weighs this, whatever the animal.
const STONE_GRAMS: u32 = 20;
/// Bones, in percent of the live weight.
const BONES_PERCENT: u32 = 10;
/// A hide, in percent of the live weight.
const HIDE_PERCENT: u32 = 7;

/// The weight its parts are worked out from: a young animal's as
/// `YOUNG_YIELD_PERCENT` of a grown one's.
pub(super) fn body_grams(weight: u32, young: bool) -> u32 {
    if young {
        weight / 100 * YOUNG_YIELD_PERCENT
    } else {
        weight
    }
    .max(1)
}

/// How many cuts the meat comes in, and what each weighs.
pub(super) fn cuts(body: u32, class: Class) -> (u32, u32) {
    let percent = if class == Class::Bird {
        BIRD_MEAT_PERCENT
    } else {
        MAMMAL_MEAT_PERCENT
    };
    let meat = (u64::from(body) * u64::from(percent) / 100) as u32;
    let count = meat.div_ceil(CUT_GRAMS).clamp(1, MOST_CUTS);
    (count, (meat / count).max(1))
}

/// What one part other than meat weighs.
pub(super) fn grams(piece: &Piece, body: u32, stone: bool) -> u32 {
    let share = |percent: u32| (u64::from(body) * u64::from(percent) / 100) as u32;
    let grams = match piece {
        Piece::Meat => share(MAMMAL_MEAT_PERCENT),
        Piece::Hide => share(HIDE_PERCENT),
        Piece::Organ(_) if stone => STONE_GRAMS,
        Piece::Organ(_) => body / 200,
        Piece::Fat(_) => body / 50,
        Piece::Other(key) if key == "bones" => share(BONES_PERCENT),
        // Few are sound enough: a drake's 2.5 kg.
        Piece::Other(key) if key == DRAGON_SCALES => body / 200,
        Piece::Other(_) => body / 100,
    };
    grams.max(5)
}
