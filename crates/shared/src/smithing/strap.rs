//! Plate's fitting (smithing plan PR 8; owner: Fit takes rivets and
//! Leatherwork's Straps): armour smithed from a sheet (plate, laminar,
//! splint, mirrors, mail and plate) is riveted and strapped at the Fit step.
//! Its straps are Leatherwork's carried Strap parts (`ItemKind::Strap`,
//! leatherwork plan PR 5), any leather; its rivets are carried `part`
//! rivets, any metal.

use super::Blank;
use crate::craft::Draft;
use crate::item::Item;

/// A rivet for every `GRAMS_A_RIVET` of plate, at least `LEAST_RIVETS`
/// (Claude's first guess: a 5.3 kg cuirass 27, a full harness well over 100).
pub const GRAMS_A_RIVET: u32 = 200;
pub const LEAST_RIVETS: u32 = 2;

/// Strap parts: one for every `GRAMS_A_STRAP` of plate, at least
/// `LEAST_STRAPS` (Claude's first guess: a cuirass's two shoulder straps
/// and a side strap, a full harness about ten).
pub const GRAMS_A_STRAP: u32 = 2_500;
pub const LEAST_STRAPS: u32 = 2;

/// What strapping a piece takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StrapUse {
    /// Rivets, counted.
    pub rivets: u32,
    /// Leather (or cloth), in grams: a scale coat's backing, lamellae's
    /// laces, ring mail's leather; none for plate.
    pub leather: u32,
    /// Strap parts, counted: plate's.
    pub straps: u32,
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
        leather: 0,
        straps: grams.div_ceil(GRAMS_A_STRAP).max(LEAST_STRAPS),
    }
}
