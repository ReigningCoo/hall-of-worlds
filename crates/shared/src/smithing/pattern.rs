//! Pattern-welded ingots (owner, 2026-12-01): two ingots welded and folded
//! again and again into one of the stronger metal, its pattern its own (not
//! a decoration). Folding evens the metal out up to 20 folds; each fold
//! costs more time and metal. Its strength comes from both metals by a
//! whole-number rule both sides share; copper alloys weld poorly, so a pair
//! with one is weaker, though worth more for its looks.

use serde::{Deserialize, Serialize};

use super::is_copper_family;
use crate::combat::metal_factor;
use crate::material::Material;
use crate::value::per_kg;

/// Folds past this help no more (owner's "up to 20 folds").
pub const HELPFUL_FOLDS: u8 = 20;
/// The most folds one weld may ask for.
pub const MOST_FOLDS: u8 = 30;
/// Strength a fold adds, per mille of a blow (Claude's first guess): 20
/// folds 100 more.
pub const FOLD_PER_MILLE: u32 = 5;
/// Strength lost when a copper alloy is in the pair, per mille.
pub const POOR_WELD_PER_MILLE: u32 = 150;
/// The least of a weld that may be the stronger metal, which names it, in
/// percent of its weight (Claude's first guess).
pub const LEAST_STRONGER_PERCENT: u32 = 25;
/// What a pattern-welded ingot is worth, in percent of a plain one of its
/// metals (Claude's first guess).
pub const PATTERN_VALUE_PERCENT: u64 = 150;
/// The same for a pair with a copper alloy: weaker, but prized for its looks
/// (mokume-gane).
pub const POOR_WELD_VALUE_PERCENT: u64 = 250;

/// An ingot's pattern: the other metal welded in, its share and the folds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pattern {
    /// The weaker metal welded into the ingot's own.
    pub with: Material,
    /// Its share of the weight, in percent (1 to 99), rounded up.
    pub with_percent: u8,
    /// How often it was folded.
    pub folds: u8,
}

/// The stronger of two metals (by `Material::tier`, the heavier piece on a
/// tie, the first on a tie of both): a pattern-welded ingot's own metal.
pub fn stronger(a: (Material, u32), b: (Material, u32)) -> (Material, u32, Material, u32) {
    let a_first = (a.0.tier(), a.1) >= (b.0.tier(), b.1);
    match a_first {
        true => (a.0, a.1, b.0, b.1),
        false => (b.0, b.1, a.0, a.1),
    }
}

/// The pattern two pieces welded with `folds` make, and the ingot's metal.
pub fn welded(a: (Material, u32), b: (Material, u32), folds: u8) -> (Material, Pattern) {
    let (own, own_grams, with, with_grams) = stronger(a, b);
    let total = (own_grams + with_grams).max(1);
    let share = (with_grams * 100).div_ceil(total).clamp(1, 99) as u8;
    let pattern = Pattern {
        with,
        with_percent: share,
        folds,
    };
    (own, pattern)
}

/// Whether enough of a weld of two pieces is the stronger metal.
pub fn enough_stronger(a: (Material, u32), b: (Material, u32)) -> bool {
    let (_, own_grams, _, with_grams) = stronger(a, b);
    own_grams * 100 >= (own_grams + with_grams) * LEAST_STRONGER_PERCENT
}

impl Pattern {
    /// Whether its pair welds poorly: either metal of the copper family.
    pub fn poor_weld(&self, own: Material) -> bool {
        is_copper_family(own) || is_copper_family(self.with)
    }

    /// How hard a blade of it hits, per mille (as `combat::metal_factor`):
    /// the two metals' factors by weight, a little more for each fold up to
    /// `HELPFUL_FOLDS`, less for a poor weld.
    pub fn strength(&self, own: Material) -> u32 {
        let with = u32::from(self.with_percent);
        let factor = |metal: Material| metal_factor(metal.tier()) as u32;
        let mean = (factor(own) * (100 - with) + factor(self.with) * with) / 100;
        let folds = u32::from(self.folds.min(HELPFUL_FOLDS)) * FOLD_PER_MILLE;
        let strength = mean + folds;
        match self.poor_weld(own) {
            true => strength.saturating_sub(POOR_WELD_PER_MILLE),
            false => strength,
        }
    }

    /// What a kilogram of it is worth in fine units, `own` its own metal: the
    /// two metals' by weight (`value::per_kg`).
    pub fn per_kg(&self, own: Material) -> u64 {
        let with = u64::from(self.with_percent.min(100));
        (per_kg(own) * (100 - with) + per_kg(self.with) * with) / 100
    }

    /// What it is worth, in percent of a plain ingot of the same metals.
    pub fn value_percent(&self, own: Material) -> u64 {
        match self.poor_weld(own) {
            true => POOR_WELD_VALUE_PERCENT,
            false => PATTERN_VALUE_PERCENT,
        }
    }
}

/// Quality steps a weld gives its ingot (owner: "a higher quality"): one,
/// and another for every 10 folds up to `HELPFUL_FOLDS` (Claude's first
/// guess).
pub fn pattern_steps(folds: u8) -> i32 {
    1 + i32::from(folds.min(HELPFUL_FOLDS) / 10)
}
