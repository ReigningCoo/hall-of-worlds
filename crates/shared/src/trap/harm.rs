//! A trap's effects in numbers (traps plan PR 2): its rolls, harm by
//! quality, bleeding lowered by dodging and Toughness, slowing, poison
//! through `coating`, an alarm's noise, burning. `now` for effects is in
//! action ticks, as every effect's; rolls are per mille, from `roll`.
//! Numbers are Claude's first guesses beside the owner's base 50% bleeding.

use super::{Harm, SetTrap, TrapPiece};
use crate::bonus::{Bonus, Effect, EndsOn, PER_CENT, Source, Stat};
use crate::combat::{Bleed, quality_factor};
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::id::Id;
use crate::item::Quality;
use crate::noise::{Noise, Source as NoiseSource};
use crate::ranged::{Tangle, ms_ticks};
use crate::spot::Spot;
use crate::vitals::Points;

/// Spikes' chance of leaving a bleeding wound before dodging and Toughness,
/// per mille (owner, 2026-12-13: 50%).
pub const BLEED_BASE_PER_MILLE: u32 = 500;
/// The most dodging takes off a bleeding chance, per mille of it.
pub const DODGE_MOST_PER_MILLE: u32 = 800;
/// How long a trap's wound bleeds, in seconds a point of its harm, and how
/// much a second, in thousandths of a point.
pub const BLEED_SECONDS_PER_POINT: u64 = 4;
pub const BLEED_RATE: u32 = 300;
/// How long a flaming trap burns where it lies, and its harm a second to
/// anyone standing in it, in thousandths of Health.
pub const BURN_SECONDS: u32 = 20;
pub const BURN_HARM: u32 = 1_000;
/// How long a deadfall knocks someone down.
pub const KNOCKDOWN_MS: u64 = 2_000;

const MEDIAN: u32 = 100;

/// A roll for trap `trap` against creature `who` at `now_ms`, for `purpose`
/// ("harm", "bleed", "free"...): 0 to 999, the same every time it is asked.
pub fn roll(trap: Id, who: Id, now_ms: u64, purpose: &str) -> u32 {
    let hash = (trap.seed().derive(purpose)).at(&[who.seed().value() as i64, now_ms as i64]);
    (hash % 1000) as u32
}

/// `harm` rolled (`roll`, per mille along its span) and scaled by
/// `quality`'s `combat::quality_factor`.
pub fn harm_of(harm: Harm, quality: Quality, roll: u32) -> Points {
    let span = u64::from(harm.most.saturating_sub(harm.least));
    let rolled = u64::from(harm.least) + span * u64::from(roll.min(999)) / 999;
    Points((rolled * quality_factor(quality) / 1000) as u32)
}

/// The dodge check against a trap (`docs/context/design/characters.md`: Athletics ›
/// Dodging with Survival › Observation, Agility): percentages of each skill
/// (0 to 100) and Agility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dodge {
    pub dodging: u32,
    pub observation: u32,
    pub agility: u16,
}

impl Dodge {
    /// How much of a bleeding chance it takes off, per mille: Dodging twice
    /// Observation's weight, by Agility against the median, at most
    /// `DODGE_MOST_PER_MILLE`.
    pub fn per_mille(self) -> u32 {
        let skill = (2 * self.dodging.min(100) + self.observation.min(100)) * 10 / 3;
        (skill * u32::from(self.agility) / MEDIAN).min(DODGE_MOST_PER_MILLE)
    }
}

/// The chance spikes leave a bleeding wound, per mille: the base, less what
/// dodging takes off, by Toughness against the median (halved at 200).
pub fn bleed_per_mille(dodge: Dodge, toughness: u16) -> u32 {
    let left = BLEED_BASE_PER_MILLE * (1000 - dodge.per_mille()) / 1000;
    left * MEDIAN / u32::from(toughness.max(1)).max(MEDIAN / 2)
}

/// The wound spikes of `harm` leave at `now`, if it bleeds a whole second.
pub fn trap_bleed(harm: Points, now: u64) -> Option<Bleed> {
    let second = ACTION_TICKS_PER_SECOND as u64;
    let ticks = u64::from(harm.milli()) * BLEED_SECONDS_PER_POINT * second / 1000;
    (ticks >= second).then_some(Bleed {
        per_second: Points(BLEED_RATE),
        until: now + ticks,
        next: now + second,
    })
}

/// Slowed by `percent` for `ms` from `now` (spikes, caltrops).
pub fn slowed(percent: i32, ms: u64, now: u64) -> Effect {
    let slow = Bonus::percent(Stat::Speed, -percent * PER_CENT);
    tangled(Tangle::Slowed, vec![slow], now, ms)
}

/// Held by `tangle` for `ms` from `now`: a hold laid on a second at a time
/// while the creature hasn't broken free (`HOLD_STEP_MS`), or a deadfall's
/// knockdown (`KNOCKDOWN_MS`).
pub fn held(tangle: Tangle, ms: u64, now: u64) -> Effect {
    tangled(tangle, Vec::new(), now, ms)
}

fn tangled(tangle: Tangle, bonuses: Vec<Bonus>, now: u64, ms: u64) -> Effect {
    Effect {
        source: Source::Entangled(tangle),
        bonuses,
        start: now,
        end: Some(now + ms_ticks(ms)),
        ends_on: EndsOn::NOTHING,
    }
}

impl SetTrap {
    /// The poison its coating leaves in a wound of `harm` it did from `now`:
    /// only a coatable device's, only if it harmed. Its coating is used up
    /// by the server.
    pub fn poison(&self, harm: Points, now: u64) -> Vec<Effect> {
        let coatable = matches!(self.piece, TrapPiece::Device(device) if device.coatable());
        match &self.coating {
            Some(coating) if coatable && harm.milli() > 0 => crate::coating::wound(coating, now),
            _ => Vec::new(),
        }
    }
}

/// An alarm going off at `at`.
pub fn alarm_noise(at: Spot) -> Noise {
    Noise::new(NoiseSource::Trap, at)
}
