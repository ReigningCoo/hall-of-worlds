//! What potions mobs carry (mob combat abilities plan PR 6): peoples may
//! start with a bottle or two, mostly Health potions, sometimes Mana ones
//! (only casters drink those). Rolled apart from the rest of their gear, as
//! their ranged weapons and shields are, so nothing else they start with
//! changes. The server drinks them in a fight (`entities/drink`).

use super::Seed;
use crate::creature::CreatureKind;
use crate::herb::Stat;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::ItemForm;
use crate::potion::{BottleForm, Contents, Dose, Liquid};
use crate::rng::Rng;

/// Where the rolls for a mob's potions start, clear of its other gear's
/// (`gear::GEAR_ROLLS`), its ranged weapon's and its shield's.
const POTION_ROLLS: i64 = 1700;
/// At most this many bottles.
const MOST_POTIONS: i64 = 2;
/// One potion in this many is a Mana potion, the rest Health.
const MANA_ONE_IN: u64 = 5;

/// A kind's chance in 100 of a first potion: each further one a third as
/// likely. First guesses.
pub(super) fn potion_chance(kind: CreatureKind) -> u64 {
    match kind {
        CreatureKind::Goblin | CreatureKind::Orc => 25,
        CreatureKind::Kobold => 20,
        CreatureKind::Giant => 15,
        _ => 0,
    }
}

/// A mob's potions, if it rolls any: bottles whose contents the server makes
/// (`give_mob_potion`).
pub(super) fn roll_potion_gear(
    roll: &impl Fn(i64) -> u64,
    kind: CreatureKind,
) -> Vec<(ItemKind, Option<Quality>)> {
    let mut chance = potion_chance(kind);
    let mut potions = Vec::new();
    for place in POTION_ROLLS..POTION_ROLLS + MOST_POTIONS {
        let mut rng = Seed::new(roll(place)).rng();
        if rng.range_u64(0, 100) >= chance {
            break;
        }
        // Mostly plain work: a quarter of them better or worse.
        let quality = match rng.range_u64(0, 8) {
            0 => Quality::Poor,
            1 => Quality::Uncommon,
            _ => Quality::Common,
        };
        potions.push((ItemKind::Bottle, Some(quality)));
        chance /= 3;
    }
    potions
}

/// Fills a new bottle for a mob with its potion, from its own id as any
/// item's form is: a Health potion of 4 to 8 steps, or one in
/// `MANA_ONE_IN` a Mana potion. `false`, leaving it as it was, for anything
/// but a bottle.
pub fn give_mob_potion(item: &mut Item) -> bool {
    if item.kind != ItemKind::Bottle {
        return false;
    }
    let mut rng: Rng = item.id.seed().derive("mob potion").rng();
    let stat = match rng.range_u64(0, MANA_ONE_IN) {
        0 => Stat::Mana,
        _ => Stat::Health,
    };
    let step = rng.range_u64(4, 9) as i16;
    let contents = Contents::new([Dose { stat, step }]);
    let look = rng.next_u64();
    let bottle = BottleForm::new(Some(Liquid::Potion(contents)), look);
    item.form = Some(ItemForm::Bottle(bottle));
    true
}

#[cfg(test)]
#[path = "potion_gear_tests.rs"]
mod tests;
