//! What a shield weighs: its face's area × its construction's weight a
//! square metre (with the facing's), its rim along the edge, then the boss,
//! grip, guige and extras. Checked against museum pieces (`docs/context/
//! research-shields.md`): see `weights_match_the_museum_pieces`.

use super::ShieldForm;
use crate::creature::Size;

/// A guige's weight, in grams.
const GUIGE_GRAMS: u32 = 150;
/// A boss is full size on a face this wide or wider, in cm; smaller on a
/// narrower one.
const FULL_BOSS_CM: u32 = 60;
/// The smallest share of a full boss, per mille, on a buckler.
const LEAST_BOSS: u32 = 400;

impl ShieldForm {
    /// The area of its face, in cm²: what it covers (curved faces count their
    /// flat width).
    pub fn face_cm2(&self) -> u32 {
        let box_cm2 = u32::from(self.height) * u32::from(self.width);
        box_cm2 * self.outline().fill() / 1000
    }

    /// What it weighs at its ordinary size, in grams.
    pub fn grams(&self) -> u32 {
        let outline = self.outline();
        // A curved face is wider round than across.
        let cm2 = u64::from(self.face_cm2()) * u64::from(outline.curve()) / 1000;
        // Thickness in tenths of a mm × density in tenths of a g/cm³ is
        // grams a m² ÷ 10.
        let main = self.construction.thickness() * self.main.density() * 10;
        let per_m2 = u64::from(main + self.facing.grams_per_m2());
        let face = cm2 * per_m2 / 10_000;
        let edge_mm = u64::from(self.height + self.width) * 10 * u64::from(outline.edge()) / 1000;
        let rim = edge_mm * u64::from(self.rim.grams_per_m()) / 1000;
        let fittings: u32 = self.grip.grams()
            + self.boss_grams()
            + if self.guige { GUIGE_GRAMS } else { 0 }
            + self.extras.iter().map(|extra| extra.grams()).sum::<u32>();
        (face + rim) as u32 + fittings
    }

    /// Its boss's weight: full on a face `FULL_BOSS_CM` across, in step with
    /// the width below that, at least `LEAST_BOSS`.
    fn boss_grams(&self) -> u32 {
        let share = (u32::from(self.width) * 1000 / FULL_BOSS_CM).clamp(LEAST_BOSS, 1000);
        self.boss.grams() * share / 1000
    }

    /// What it weighs at this size: size in each direction, so twice as big
    /// is eight times as heavy.
    pub fn grams_at(&self, size: Size) -> u32 {
        let quarters = u64::from(size.quarters());
        (u64::from(self.grams()) * quarters * quarters * quarters / 64) as u32
    }
}
