//! Dyes through Alchemy (tailoring plan PR 2, owner 2026-12-01): dyestuffs
//! ground with water in the Mortar (`Step::Grind`), extracted with water in
//! the Retort, make bottles of Dye (`Product::Dye`), not potions; Alum as the
//! Retort's solid fixes one. Alum is made from Alum Stone as Salt is: leached
//! with water in the Retort, the Alembic leaving the Alum behind. Oak galls
//! alone make Ink instead (`Product::Ink`, companions' home PR 6).

use super::Refused;
use crate::dye::Tint;
use crate::dyestuff::{Dyeing, Dyestuff, Mordant};
use crate::herb::Rgb;

/// Bottles of dye each dyestuff ground can give, the water poured over it
/// in the Retort deciding how many up to this (Claude's first guess).
pub const BOTTLES_A_DYESTUFF: u32 = 2;

/// Alum made from each Alum Stone leached and distilled (200 g of stone,
/// 50 g of Alum each: Claude's first guess).
pub const ALUM_A_STONE: u32 = 2;

/// A dye's purity score, before the Pelican and a bench raise it: Common
/// (`brewing::quality_of_purity`).
pub const DYE_PURITY: i32 = 12;

/// The dyestuffs a Grind holds between steps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct DyeBatch {
    /// Each dyestuff's colour, one a dyestuff.
    pub colours: Vec<Rgb>,
    /// Whether any wants a mordant (alum or iron).
    pub wants_mordant: bool,
    /// Whether Alum has gone in.
    pub alum: bool,
    /// Whether it is oak galls alone: Ink rather than a dye (companions'
    /// home PR 6, Claude's choice of oak galls over Ash and oil).
    pub ink: bool,
}

impl DyeBatch {
    /// Dyestuffs ground together: refused with none.
    pub fn ground(dyes: &[Dyeing]) -> Result<Self, Refused> {
        if dyes.is_empty() {
            return Err(Refused::NoHerbs);
        }
        Ok(Self {
            colours: dyes.iter().map(|dye| dye.colour).collect(),
            wants_mordant: dyes.iter().any(|dye| dye.mordant != Mordant::None),
            alum: false,
            ink: (dyes.iter()).all(|dye| *dye == Dyestuff::OakGalls.dyeing()),
        })
    }

    /// The dye it makes: the colours averaged (rounded to the nearest),
    /// fixed when Alum went in or nothing wanted a mordant.
    pub fn tint(&self) -> Tint {
        let count = self.colours.len().max(1) as u32;
        let average = |channel: fn(&Rgb) -> u8| {
            let sum: u32 = self.colours.iter().map(|c| u32::from(channel(c))).sum();
            ((sum * 2 + count) / (count * 2)) as u8
        };
        Tint {
            colour: Rgb(average(|c| c.0), average(|c| c.1), average(|c| c.2)),
            fixed: self.alum || !self.wants_mordant,
        }
    }

    /// How many bottles it fills from `units` of water.
    pub fn bottles(&self, units: u32) -> u32 {
        units.min(self.colours.len() as u32 * BOTTLES_A_DYESTUFF)
    }
}
