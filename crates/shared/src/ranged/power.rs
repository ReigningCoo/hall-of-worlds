//! How hard a shot or throw flies (ranged weapons plan PR 4): the energy it
//! leaves with, in millijoules, from a bow's or crossbow's draw, or from the
//! speed an arm, a sling, a spear-thrower or a breath gives what it sends;
//! its speed from that and its weight; how far it can go before its momentum
//! is spent; and the harm it carries. Whole numbers, first guesses after the
//! research's speeds and ranges, to tune by playing.

use super::{Family, HeldLauncher};
use crate::combat::{MM_PER_UNIT, strength_hits};

/// Millijoules a kgf of a bow's draw stores and gives an arrow: a 0.5 m
/// power stroke, the force rising from nothing, three quarters given (a
/// 30 kgf bow about 55 J, an English longbow of 70 about 130).
const BOW_MJ_PER_KGF: u64 = 1840;
/// A crossbow's: a short stroke (about 0.2 m), half given (a 340 kgf
/// arbalest about 170 J).
const CROSSBOW_MJ_PER_KGF: u64 = 500;
/// Speeds given by muscle at median Strength, in mm/s: a sling's stone, a
/// staff sling's, a spear-thrower's dart, a throw; a blowgun's breath is
/// the same for everyone.
const SLING_MM_S: u64 = 30_000;
const STAFF_SLING_MM_S: u64 = 35_000;
const SPEAR_THROWER_MM_S: u64 = 28_000;
const THROW_MM_S: u64 = 20_000;
const BLOWGUN_MM_S: u64 = 60_000;
/// Heavier than this, a throw is slower (by the square root).
const THROW_FULL_GRAMS: u64 = 800;
/// Gravity, mm/s²: the furthest a flight goes is speed² over it.
const GRAVITY_MM_S2: u64 = 9_807;
/// Harm per square root of energy: thousandths of Health squared per mJ (a
/// 55 J arrow 4.4 Health, a 170 J bolt 7.8, a 1 J blowgun dart 0.6).
const HARM_SQUARED_PER_MJ: u64 = 360;
/// The furthest any flight goes, in units (64 cells), so a level's edge is
/// never far behind a miss.
pub const MAX_FLIGHT_UNITS: u64 = 64 * 240;

/// What leaves the weapon or the hand: how heavy, how fast, how hard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Launch {
    pub grams: u32,
    /// Millijoules.
    pub energy: u64,
    /// mm/s.
    pub speed: u64,
}

impl Launch {
    /// From its energy and weight.
    pub fn of_energy(grams: u32, energy: u64) -> Self {
        let grams = grams.max(1);
        let speed = (energy * 2_000_000 / u64::from(grams)).isqrt();
        Self {
            grams,
            energy,
            speed,
        }
    }

    /// From its speed and weight.
    pub fn of_speed(grams: u32, speed: u64) -> Self {
        let grams = grams.max(1);
        let energy = u64::from(grams) * speed * speed / 2_000_000;
        Self {
            grams,
            energy,
            speed,
        }
    }

    /// Its harm before anything else counts, in thousandths of Health.
    pub fn harm(&self) -> u64 {
        (self.energy * HARM_SQUARED_PER_MJ).isqrt()
    }

    /// How far it can fly before its momentum is spent, in units: as far as
    /// a shot at 45° would go, never past `MAX_FLIGHT_UNITS`.
    pub fn range(&self) -> u64 {
        (self.speed * self.speed / GRAVITY_MM_S2 / u64::from(MM_PER_UNIT)).min(MAX_FLIGHT_UNITS)
    }

    /// Its speed in units a second.
    pub fn units_per_second(&self) -> u64 {
        (self.speed / u64::from(MM_PER_UNIT)).max(1)
    }
}

/// What `held` sends `grams` off with, in someone of `strength`'s hands. A
/// bow too heavy for them is only drawn part way; a crossbow is spanned in
/// full whoever spans it.
pub fn launch(held: &HeldLauncher, strength: u16, grams: u32) -> Launch {
    let size = held.item.made.size;
    let arm = |speed: u64| speed * strength_hits(strength) / 1000;
    match (held.family(), held.ranged()) {
        (Family::Bow, Some(form)) => {
            let asked = u64::from(form.strength_asked(size).unwrap_or(1).max(1));
            let drawn = (u64::from(strength) * 1000 / asked).min(1000);
            let draw = u64::from(form.draw_at(size)) * drawn / 1000;
            Launch::of_energy(grams, draw * BOW_MJ_PER_KGF)
        }
        (Family::Crossbow, Some(form)) => {
            Launch::of_energy(grams, u64::from(form.draw_at(size)) * CROSSBOW_MJ_PER_KGF)
        }
        (Family::Sling, Some(form)) => {
            let speed = match form.design {
                super::Design::StaffSling => STAFF_SLING_MM_S,
                _ => SLING_MM_S,
            };
            Launch::of_speed(grams, arm(speed))
        }
        (Family::SpearThrower, _) => Launch::of_speed(grams, arm(SPEAR_THROWER_MM_S)),
        (Family::Blowgun, _) => Launch::of_speed(grams, BLOWGUN_MM_S),
        _ => {
            let mut speed = arm(THROW_MM_S);
            if u64::from(grams) > THROW_FULL_GRAMS {
                let share = (THROW_FULL_GRAMS * 1_000_000 / u64::from(grams)).isqrt();
                speed = speed * share / 1000;
            }
            Launch::of_speed(grams, speed)
        }
    }
}
