//! A deadly poison waiting while its player is logged out (owner): it neither
//! starts nor drains, nor does Health come back while it is draining, and it
//! carries on from there when they return. Every other effect runs on.

use super::{Sheet, Situation};
use crate::bonus::{Effect, Pending, Source, Stat};
use crate::fungus::FungusTag;
use crate::vitals::{Track, Vital};

impl Sheet {
    /// Whether a deadly poison is on it, or will start.
    pub fn deadly_poisoned(&self) -> bool {
        !self.deadly_poisons().is_empty()
    }

    /// The fungi whose poison on it is deadly, now or in a part still to
    /// start: all their parts wait together, so a false recovery stays as long.
    fn deadly_poisons(&self) -> Vec<FungusTag> {
        (self.effects.0.iter())
            .chain(self.later.0.iter().map(|pending| &pending.effect))
            .filter(|effect| {
                let deadly = Stat::DeadlyDrain(Vital::Health);
                effect.bonuses.iter().any(|bonus| bonus.stat == deadly)
            })
            .filter_map(|effect| match effect.source {
                Source::FungusPoison(tag) => Some(tag),
                _ => None,
            })
            .collect()
    }

    /// Its player was away from the tick `left` until `now`: its deadly
    /// poisons are put off by as long. Whether it had any.
    pub fn wait_poisons(&mut self, situation: Situation, left: u64, now: u64) -> bool {
        let away = now.saturating_sub(left);
        let tags = self.deadly_poisons();
        if away == 0 || tags.is_empty() {
            return false;
        }
        let waits = |effect: &Effect| matches!(effect.source, Source::FungusPoison(tag) if tags.contains(&tag));
        self.forget_ended(situation, left);
        let draining = self.limits(situation, left).restore.deadly;
        // Everything else runs its course without them.
        let on: Vec<Effect> = self.change_effects(situation, left, |effects| {
            effects.0.extract_if(.., |effect| waits(effect)).collect()
        });
        let (later, others): (Vec<Pending>, Vec<Pending>) =
            (std::mem::take(&mut self.later.0).into_iter()).partition(|p| waits(&p.effect));
        self.later.0 = others;
        let (held, most) = (self.vitals.health, self.limits(situation, left).health);
        self.forget_ended(situation, now);
        if draining {
            let most = (most, self.limits(situation, now).health);
            self.vitals.health = held_until(held, most, away);
        }
        let put_off = |effect: Effect| Effect {
            start: effect.start + away,
            end: effect.end.map(|end| end + away),
            ..effect
        };
        self.change_effects(situation, now, |effects| {
            effects.0.extend(on.into_iter().map(put_off));
        });
        self.later
            .0
            .extend(later.into_iter().map(|pending| Pending {
                effect: put_off(pending.effect),
                ..pending
            }));
        true
    }
}

/// Health as it was when its player left, now, as its most went from the
/// first of `most` to the second.
fn held_until(health: Track, most: (u32, u32), away: u64) -> Track {
    let mut health = health.put_off(away);
    health.rescale(most.0, most.1);
    health
}

#[cfg(test)]
#[path = "waiting_tests.rs"]
mod tests;
