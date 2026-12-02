//! Quenching, a last stage such as a sword's (owner): water, brine or oil
//! leave the item plain at its quality; a potion leaves a weak lasting bonus,
//! its strongest effect at `QUENCH_PERCENT` of what drinking it gives, and
//! the item counts as magic. Less control than a future enchanting craft.

use serde::{Deserialize, Serialize};

use crate::bonus::{Bonus, Stat as BonusStat};
use crate::brewing::{ATTRIBUTE_PER_STEP, VITAL_PER_STEP};
use crate::herb::Stat;
use crate::item::Item;
use crate::potion::{Contents, Liquid, Water};
use crate::vitals::{PER_POINT, Vital};

/// The share of a potion's strongest effect a quenched item keeps (Claude's
/// first guess): a tenth of drinking's.
pub const QUENCH_PERCENT: i32 = 10;

/// What something is quenched in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quench {
    Water,
    /// Salt water.
    Brine,
    Oil,
    Potion(Contents),
}

impl Quench {
    /// What a carried bottle quenches in, if anything: any water but salt is
    /// water, salt water brine, any oil, a potion.
    pub fn of(bottle: &Item) -> Option<Quench> {
        Some(match bottle.bottle()?.liquid.as_ref()? {
            Liquid::Water(Water::Salt) => Self::Brine,
            Liquid::Water(_) => Self::Water,
            Liquid::Oil(_) => Self::Oil,
            Liquid::Potion(contents) => Self::Potion(contents.clone()),
            _ => return None,
        })
    }

    /// Quenches a finished item: a potion with an effect it can keep leaves
    /// that, and makes the item magic.
    pub fn apply(&self, item: &mut Item) {
        if let Self::Potion(contents) = self
            && let Some(quenched) = Quenched::of(contents)
        {
            item.quenched = Some(quenched);
            item.made.magical = true;
        }
    }
}

/// The effect a potion's quench left on an item (`Item::quenched`), worn or
/// held like its other bonuses (`bonus::item_bonuses`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Quenched {
    pub stat: Stat,
    /// The dose it came from, in whole steps (harmful below 0).
    pub step: i16,
}

impl Quenched {
    /// The strongest dose that can last (an attribute, Health or Mana; not
    /// Darkvision), the first in `Stat`'s order on a tie.
    pub fn of(contents: &Contents) -> Option<Self> {
        (contents.doses().iter())
            .filter(|dose| dose.step != 0 && lasting(dose.stat))
            .fold(None, |best: Option<Self>, dose| match best {
                Some(b) if b.step.unsigned_abs() >= dose.step.unsigned_abs() => Some(b),
                _ => Some(Self {
                    stat: dose.stat,
                    step: dose.step,
                }),
            })
    }

    /// What it gives: `QUENCH_PERCENT` of drinking's, Health and Mana as
    /// their most.
    pub fn bonus(&self) -> Option<Bonus> {
        let step = i32::from(self.step);
        let (stat, milli) = match self.stat {
            Stat::Health => (
                BonusStat::Most(Vital::Health),
                step * VITAL_PER_STEP * PER_POINT as i32,
            ),
            Stat::Mana => (
                BonusStat::Most(Vital::Mana),
                step * VITAL_PER_STEP * PER_POINT as i32,
            ),
            stat => (
                BonusStat::Attribute(stat.attribute()?),
                step * ATTRIBUTE_PER_STEP,
            ),
        };
        Some(Bonus::flat(stat, milli * QUENCH_PERCENT / 100))
    }
}

fn lasting(stat: Stat) -> bool {
    matches!(stat, Stat::Health | Stat::Mana) || stat.attribute().is_some()
}
