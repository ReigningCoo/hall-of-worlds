//! How well an item works for someone: a factor in thousandths, from nothing at
//! half of what it asks to full at all of it. Nothing is ever refused.

use super::kind::{Requirement, item_requirements};
use crate::bonus::{Amount, Bonus, item_bonuses};
use crate::item::Item;
use crate::sheet::Attributes;

/// The factor when everything asked is met: thousandths, so 1000 is 100%.
pub const FULL: u32 = 1000;

/// How well something asking `min` works with `value`: 0 at half of `min` or
/// less, rising in a straight line to `FULL` at `min` or more.
pub fn factor_for(min: u16, value: u16) -> u32 {
    if min == 0 {
        return FULL;
    }
    // (value − min/2) ÷ (min/2), worked in doubles so halves don't round.
    let over_half = (2 * i64::from(value) - i64::from(min)).max(0);
    (over_half * i64::from(FULL) / i64::from(min)).min(i64::from(FULL)) as u32
}

/// How well something with these requirements works with these attributes: the
/// lowest of the attributes' factors (skills and kinds don't change it).
pub fn effectiveness(requirements: &[Requirement], attributes: &Attributes) -> u32 {
    requirements
        .iter()
        .filter_map(|requirement| match *requirement {
            Requirement::Attribute { attribute, min } => {
                Some(factor_for(min, attributes.get(attribute)))
            }
            Requirement::Skill { .. } | Requirement::Kinds(_) => None,
        })
        .min()
        .unwrap_or(FULL)
}

/// What this item gives while worn by someone with these attributes (their own
/// with effects, never other worn items', so nothing goes round in a loop): its
/// good bonuses times its effectiveness (and footwear's and clothes' times
/// how well they work as they wear), its bad ones always in full (less of
/// a stat, or more of one worse when higher: `Stat::worse_when_higher`).
pub fn effective_bonuses(item: &Item, attributes: &Attributes) -> Vec<Bonus> {
    let factor = effectiveness(&item_requirements(item), attributes) * worn_factor(item) / FULL;
    faded(item_bonuses(item), factor)
}

/// What this item gives as worn as it is, whoever wears it: as
/// `effective_bonuses`, leaving out what it asks (`Inventory::worn_totals`).
pub(crate) fn worn_bonuses(item: &Item) -> Vec<Bonus> {
    faded(item_bonuses(item), worn_factor(item))
}

/// These with the good ones times the factor, the bad ones as they are.
fn faded(mut bonuses: Vec<Bonus>, factor: u32) -> Vec<Bonus> {
    if factor < FULL {
        for bonus in &mut bonuses {
            let worse_when_higher = bonus.stat.worse_when_higher();
            bonus.amount = scaled(bonus.amount, worse_when_higher, factor);
        }
    }
    bonuses
}

/// How well worn footwear and clothes give their good bonuses as they wear
/// (durability plan PR 4): `durability::effectiveness` in thousandths; other
/// items in full here (weapons, armour and shields work by it elsewhere).
fn worn_factor(item: &Item) -> u32 {
    use crate::durability::{FULL as WHOLE, Wears, effectiveness, wears};
    match wears(item.kind) {
        Some(Wears::Footwear | Wears::Clothes) => {
            u32::from(effectiveness(item.condition.now)) * FULL / u32::from(WHOLE)
        }
        _ => FULL,
    }
}

/// A good amount times the factor; a bad one as it is. Of a stat worse when
/// higher (harm taken), less is good.
fn scaled(amount: Amount, worse_when_higher: bool, factor: u32) -> Amount {
    let times = |milli: i32| {
        let good = if worse_when_higher {
            milli < 0
        } else {
            milli > 0
        };
        if good {
            (i64::from(milli) * i64::from(factor) / i64::from(FULL)) as i32
        } else {
            milli
        }
    };
    match amount {
        Amount::Flat(milli) => Amount::Flat(times(milli)),
        Amount::Percent(milli) => Amount::Percent(times(milli)),
    }
}
