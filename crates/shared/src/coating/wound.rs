//! A coated hit: whether the poison gets in (`enters`: a cut or a stab that
//! harmed), and what it does then (`wound`), as a paste's doses do at full
//! strength in the blood: attributes lowered for as long as a potion of the
//! paste's quality lasts (`brewing::duration_ticks`), Health and Mana drained
//! by drinking's 5 a step (`brewing::VITAL_PER_STEP`) over `DRAIN_SECONDS`.

use serde::{Deserialize, Serialize};

use super::Coating;
use crate::bonus::{Bonus, Effect, EndsOn, Source, Stat as BonusStat};
use crate::brewing::{ATTRIBUTE_PER_STEP, VITAL_PER_STEP, duration_ticks};
use crate::combat::DamageType;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::herb::Stat;
use crate::vitals::{PER_POINT, Points, Vital};

/// Over how long a wound's poison drains Health and Mana.
pub const DRAIN_SECONDS: u32 = 10;

/// A coating's two effects on whoever is wounded, each its own source, so
/// another coated hit starts each again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Wound {
    /// Health and Mana drained.
    Draining,
    /// Attributes lowered.
    Weakening,
}

/// Whether a hit of `damage` that did `harm` lets a coating in: an edge or a
/// point that drew blood (`None`: a body struck as a whole).
pub fn enters(damage: Option<DamageType>, harm: Points) -> bool {
    harm.milli() > 0 && damage != Some(DamageType::Blunt)
}

/// What `coating` does in a wound from `now`: the draining and weakening
/// effects it has (none for doses doing nothing, like Darkvision's).
pub fn wound(coating: &Coating, now: u64) -> Vec<Effect> {
    let mut drains = Vec::new();
    let mut lowers = Vec::new();
    for dose in coating.contents.doses() {
        let step = i32::from(dose.step).min(0).unsigned_abs();
        let drained = |vital| {
            let milli = step * VITAL_PER_STEP as u32 * PER_POINT / DRAIN_SECONDS;
            Bonus::flat(BonusStat::Drain(vital), milli as i32)
        };
        match dose.stat {
            Stat::Health => drains.push(drained(Vital::Health)),
            Stat::Mana => drains.push(drained(Vital::Mana)),
            stat => {
                if let Some(attribute) = stat.attribute() {
                    let amount = -(step as i32) * ATTRIBUTE_PER_STEP;
                    lowers.push(Bonus::flat(BonusStat::Attribute(attribute), amount));
                }
            }
        }
    }
    let second = ACTION_TICKS_PER_SECOND as u64;
    let lasting = [
        (Wound::Draining, drains, u64::from(DRAIN_SECONDS) * second),
        (Wound::Weakening, lowers, duration_ticks(coating.quality)),
    ];
    lasting
        .into_iter()
        .filter(|(_, bonuses, _)| !bonuses.is_empty())
        .map(|(wound, bonuses, ticks)| Effect {
            source: Source::Coated(wound),
            bonuses,
            start: now,
            end: Some(now + ticks),
            ends_on: EndsOn::NOTHING,
        })
        .collect()
}
