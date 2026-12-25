//! Bleeding (combat feedback plan PR 5, owner 2026-12-12): a critical hit
//! that cut or stabbed (`blood::bleeds`), struck with a weapon skill of at
//! least `BLEED_LEAST_PERCENT`, leaves a wound bleeding for
//! `SECONDS_PER_POINT` seconds a point of the hit. It harms `WOUND_RATE` once
//! a second, whatever the skill, so it bleeds about the hit again in all
//! (owner, 2026-12-24). Kept by the server per
//! creature, never saved; shown as an effect (`bonus::Source::Bleeding`)
//! with no bonuses, so it is never a drain the client refills against.

use super::Struck;
use crate::bonus::{Effect, EndsOn, Source};
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::vitals::{PER_POINT, Points};

/// The least weapon skill, as a percentage, a critical bleeds at (owner,
/// 2026-12-12: a gate like `HIDDEN_LEAST_PERCENT`).
pub const BLEED_LEAST_PERCENT: u64 = 25;

/// How long a wound bleeds, in seconds a point of the hit's harm.
pub const SECONDS_PER_POINT: u64 = 5;

/// What a wound bleeds a second: the hit's harm over the time it lasts.
pub const WOUND_RATE: Points = Points(PER_POINT / SECONDS_PER_POINT as u32);

const SECOND: u64 = ACTION_TICKS_PER_SECOND as u64;

/// A bleeding wound: its harm a second, the tick it stops by, and the tick
/// it next harms at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bleed {
    pub per_second: Points,
    pub until: u64,
    pub next: u64,
}

impl Bleed {
    /// The bleeding a hit leaves at `now`, if any: a `critical` one that
    /// struck with a cut or a stab, did `harm` (as it landed, the critical's
    /// doubling in) and was dealt at `skill_percent` weapon skill. None too
    /// for a hit too slight to bleed a whole second.
    pub fn of(
        critical: bool,
        struck: Option<Struck>,
        harm: Points,
        skill_percent: u64,
        now: u64,
    ) -> Option<Self> {
        let sharp = struck.is_some_and(|struck| crate::blood::bleeds(struck.damage));
        if !critical || !sharp || skill_percent < BLEED_LEAST_PERCENT {
            return None;
        }
        let ticks = u64::from(harm.milli()) * SECONDS_PER_POINT * SECOND / u64::from(PER_POINT);
        (ticks >= SECOND).then_some(Self {
            per_second: WOUND_RATE,
            until: now + ticks,
            next: now + SECOND,
        })
    }

    /// A new wound on top of this one: it bleeds as the worse of the two,
    /// for as long as the longer, keeping this one's beat.
    pub fn joined(self, new: Self) -> Self {
        Self {
            per_second: self.per_second.max(new.per_second),
            until: self.until.max(new.until),
            next: self.next,
        }
    }

    /// Whether it has stopped by `tick`.
    pub fn stopped(&self, tick: u64) -> bool {
        self.next > self.until || tick > self.until
    }

    /// Its harm, if one is due at `tick`, moving on to the next second.
    pub fn due(&mut self, tick: u64) -> Option<Points> {
        if tick < self.next || self.stopped(tick) {
            return None;
        }
        self.next += SECOND;
        Some(self.per_second)
    }

    /// The effect shown for it from `start`: no bonuses, ending with it.
    pub fn effect(&self, start: u64) -> Effect {
        Effect {
            source: Source::Bleeding,
            bonuses: Vec::new(),
            start,
            end: Some(self.until),
            ends_on: EndsOn::NOTHING,
        }
    }
}
