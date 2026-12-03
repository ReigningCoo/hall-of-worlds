//! What a blunt weapon weighs: its head's and haft's volume by their
//! materials' densities, and fixed amounts for the parts on them. First
//! guesses, calibrated to museum pieces (a flanged mace of 53 cm 850 g, a
//! horseman's hammer about 1 kg, a long war hammer 2.6 kg).

use super::{Back, BluntForm, Build, Join, Top};
use crate::creature::Size;

impl BluntForm {
    /// What it weighs at its ordinary size, in grams.
    pub fn grams(&self) -> u32 {
        let pieces = match self.build {
            Build::Joined | Build::Cord | Build::Lash => self.tails.max(1) as u64,
            _ => 1,
        };
        let head_mm3 = self.head as u64 * self.girth as u64 * pieces;
        let head = head_mm3 * self.head_material.density() as u64 / 10_000;
        let haft = self.haft_grams() as u64;
        let spikes = if self.spikes { 60 } else { 0 };
        let top = match self.top {
            Top::None => 0,
            Top::ShortSpike => 60,
            Top::LongSpike => 150,
        };
        let back = match self.back {
            Back::None => 0,
            Back::Peen | Back::Claw | Back::Wedge => 80,
            Back::Beak | Back::Spike | Back::Pick | Back::Adze => 60,
        };
        let joins = self.sections.max(2) as u32 - 1;
        let join = joins
            * match self.join {
                Join::None => 0,
                Join::Chain => 150,
                Join::Rings => 20,
                Join::Rope | Join::Thong => 30,
            };
        let join = if self.build == Build::Cord { 0 } else { join };
        let fittings: u32 = self.fittings.iter().map(|fitting| fitting.grams()).sum();
        (head + haft) as u32 + spikes + top + back + join + fittings
    }

    /// What its haft weighs at its ordinary size, in grams: the part Woodwork
    /// adds to a smith's head (`shared::part`).
    pub fn haft_grams(&self) -> u32 {
        let thickness = self.thickness as u64;
        let haft_mm3 = match self.build {
            Build::Hand => 0,
            _ => self.handle as u64 * thickness * thickness * 785 / 1000,
        };
        (haft_mm3 * self.haft_material.density() as u64 / 10_000) as u32
    }

    /// What it weighs at this size: size in each direction, so twice as big is
    /// eight times as heavy.
    pub fn grams_at(&self, size: Size) -> u32 {
        let quarters = size.quarters() as u64;
        (self.grams() as u64 * quarters * quarters * quarters / 64) as u32
    }
}
