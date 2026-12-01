//! What comes back (ranged weapons plan PR 7, owner 2026-11-30): a boomerang
//! that meets nobody flies back to where it was thrown from, to be caught
//! (by a roll on the boomerang skill and Agility) or else to land there;
//! nets, lassos and harpoons are on a line, pulled back to the thrower's
//! hands once they stop or let go, if the thrower is still within the
//! line's reach (else it lies where it is). So are the aklys on its strap
//! and the rope dart on its cord (blunt weapons plan PR 4). Numbers are first
//! guesses.

use super::{Ending, Family, Flight};
use crate::combat::{MEDIAN, MM_PER_UNIT};
use crate::facing::Heading;
use crate::item::Item;
use crate::item_form::ItemForm;
use crate::spot::Spot;

/// A boomerang comes back at this share of the speed it left at, in percent.
pub const RETURN_SPEED_PERCENT: u64 = 70;
/// A line is pulled in this fast, in units a second (4 m/s).
pub const PULL_UNITS_PER_SECOND: u64 = 4_000 / MM_PER_UNIT as u64;
/// A net's line and a harpoon's, in millimetres; a lasso's is its own length.
pub const NET_LINE_MM: u64 = 10_000;
pub const HARPOON_LINE_MM: u64 = 12_000;
/// An aklys's strap, in millimetres (Claude's first guess: the research has
/// none); a rope dart's cord is its own length.
pub const AKLYS_LINE_MM: u64 = 3_000;
/// The chance of catching a boomerang coming back at no skill and median
/// Agility, per mille, and the most and least it can be.
pub const CATCH_PER_MILLE: u64 = 500;
pub const CATCH_LIMITS: (u64, u64) = (100, 950);

/// Whether `item` comes back to its thrower by itself: a boomerang.
pub fn returns(item: &Item) -> bool {
    matches!(&item.form, Some(ItemForm::Ranged(form)) if form.family() == Family::Boomerang)
}

/// How far `item`'s line reaches, in units, if it is on one: a net's, a
/// harpoon's and an aklys's fixed, a lasso's and a rope dart's its length.
pub fn line_units(item: &Item) -> Option<u64> {
    let mm = match &item.form {
        Some(ItemForm::Ranged(form)) => match form.family() {
            Family::Net => NET_LINE_MM,
            Family::Lasso => u64::from(form.length),
            _ => return None,
        },
        Some(ItemForm::Blade(blade)) if blade.name() == "Harpoon" => HARPOON_LINE_MM,
        Some(ItemForm::Blunt(blunt)) => match blunt.name() {
            "Aklys" => AKLYS_LINE_MM,
            "Rope Dart" => u64::from(blunt.handle),
            _ => return None,
        },
        _ => return None,
    };
    Some(mm / MM_PER_UNIT as u64)
}

/// The chance per mille of catching a boomerang coming back, at `skill` %
/// with `agility`: half at no skill, a point more per percent, by Agility
/// against the median.
pub fn catch_per_mille(skill: u64, agility: u16) -> u64 {
    let chance = (CATCH_PER_MILLE + skill.min(100) * 5) * u64::from(agility) / MEDIAN;
    chance.clamp(CATCH_LIMITS.0, CATCH_LIMITS.1)
}

impl Flight {
    /// A flight straight from `from` to `to` at `speed` units a second, at
    /// the height of the ground `height` (a boomerang coming back, a line
    /// pulled in), ending in its thrower's hands (`Ending::Back`): nothing
    /// stops it.
    pub fn straight(from: Spot, to: Spot, height: i32, speed: u64) -> Self {
        let heading = Heading::towards(from, to).unwrap_or_default();
        Self {
            from,
            to,
            height,
            heading,
            length: from.distance(to),
            speed: speed.max(1),
            ending: Ending::Back,
        }
    }

    /// This flight's way back, from its end to where it left, at
    /// `RETURN_SPEED_PERCENT` of its speed.
    pub fn returning(&self) -> Self {
        let speed = self.speed * RETURN_SPEED_PERCENT / 100;
        Self::straight(self.to, self.from, self.height, speed)
    }
}
