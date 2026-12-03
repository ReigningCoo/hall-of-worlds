//! Plate's fitting (smithing plan PR 8; owner: Fit takes rivets and
//! Leatherwork's Straps): armour smithed from a sheet (plate, laminar,
//! splint, mirrors, mail and plate) is riveted and strapped at the Fit step.
//! Its straps are cut from carried leather stock until Leatherwork's Strap
//! parts exist; its rivets are carried `part` rivets, any metal.

use super::Blank;
use crate::craft::Draft;
use crate::item::Item;

/// A rivet for every `GRAMS_A_RIVET` of plate, at least `LEAST_RIVETS`
/// (Claude's first guess: a 5.3 kg cuirass 27, a full harness well over 100).
pub const GRAMS_A_RIVET: u32 = 200;
pub const LEAST_RIVETS: u32 = 2;

/// Straps' leather: `STRAP_GRAMS_A_KG` a kilogram of plate, at least
/// `LEAST_STRAPS` (Claude's first guess: a cuirass's shoulder and side
/// straps about 64 g).
pub const STRAP_GRAMS_A_KG: u32 = 12;
pub const LEAST_STRAPS: u32 = 10;

/// What strapping a piece takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StrapUse {
    /// Rivets, counted.
    pub rivets: u32,
    /// Leather for the straps, in grams.
    pub leather: u32,
}

/// Whether `draft` is strapped and riveted at Fit: armour from a sheet.
pub fn strapped(draft: &Draft) -> bool {
    Blank::for_draft(draft) == Some(Blank::Sheet)
}

/// What strapping `item` takes, by its weight.
pub fn strap_use(item: &Item) -> StrapUse {
    let grams = item.own_weight();
    StrapUse {
        rivets: grams.div_ceil(GRAMS_A_RIVET).max(LEAST_RIVETS),
        leather: (grams * STRAP_GRAMS_A_KG / 1000).max(LEAST_STRAPS),
    }
}
