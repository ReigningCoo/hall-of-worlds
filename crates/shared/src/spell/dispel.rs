//! Void alone in a step (owner, 2026-12-09): a dispel, taking spells' effects
//! away a count at a time. Each Void cuts the spell's effect that would end
//! soonest by one count's time (`seconds_of(part, 1)`), ending it once that
//! is all it had left: two Voids on three Lights leave one Light's time.
//! Only spells' effects: never potions, food, drink, coatings or fungi.

use crate::bonus::{Effect as Timed, Source};
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::sheet::{Sheet, Situation};

use super::lasting::seconds_of;

/// Cuts `voids` counts off the spells' effects among `effects` lasting at
/// `now`, the soonest to end first. Whether any was cut.
pub fn dispel(effects: &mut Vec<Timed>, voids: u32, now: u64) -> bool {
    let mut changed = false;
    for _ in 0..voids {
        let soonest = (effects.iter().enumerate())
            .filter(|(_, e)| matches!(e.source, Source::Spell(_)) && e.lasts(now))
            .min_by_key(|(_, e)| e.end.unwrap_or(u64::MAX))
            .map(|(index, _)| index);
        let Some(index) = soonest else {
            break;
        };
        changed = true;
        let effect = &mut effects[index];
        let Source::Spell(part) = effect.source else {
            break;
        };
        let count = seconds_of(part, 1) * ACTION_TICKS_PER_SECOND as u64;
        match effect.end {
            Some(end) if end.saturating_sub(now) > count => effect.end = Some(end - count),
            _ => {
                effects.remove(index);
            }
        }
    }
    changed
}

impl Sheet {
    /// `voids` Voids dispelling (`dispel`), keeping Health's and Mana's
    /// share. Whether anything was.
    pub fn dispel_stacks(&mut self, voids: u32, situation: Situation, now: u64) -> bool {
        if !dispel(&mut self.effects.0.clone(), voids, now) {
            return false;
        }
        self.change_effects(situation, now, |effects| {
            dispel(&mut effects.0, voids, now);
        });
        true
    }
}
