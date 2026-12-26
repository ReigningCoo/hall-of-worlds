//! A potion off the ground for a mob in a fight (mob combat abilities plan
//! PR 7): only one it would drink now, by the same rule as its own
//! (`turn`): hurt enough for a Health potion to score `DRINK_AT_LEAST`, no
//! heal by spell to cast instead, and no Health potion of its own ready.

use shared::brewing::Combination;
use shared::grimoire::Grimoire;
use shared::herb::Stat;
use shared::item::Item;
use shared::vitals::{Points, Vital};

use super::super::super::Mob;
use super::super::{heal_reserve, hurt};
use super::need::{DRINK_AT_LEAST, for_health};
use super::turn::pick;

/// How much `mob`, `pressed` by an enemy next to it or not, needs a Health
/// potion it doesn't carry to drink now; `None` if it doesn't.
pub(in crate::entities) fn needs_potion(
    mob: &Mob,
    grimoire: &Grimoire,
    pressed: bool,
    tick: u64,
) -> Option<i32> {
    if !mob.drinks_potions() {
        return None;
    }
    let limits = mob.limits();
    let mana = mob.vitals.at(Vital::Mana, limits, tick);
    let heal =
        (mob.magic(grimoire)).and_then(|magic| heal_reserve(&magic, Points::whole(limits.mana)));
    if heal.is_some_and(|cost| mana >= cost) || pick(mob, Stat::Health, tick).is_some() {
        return None;
    }
    let need = for_health(hurt(mob, tick), pressed);
    (need >= DRINK_AT_LEAST).then_some(need)
}

/// Whether `mob` could drink `item` now for Health: a potion giving some,
/// nothing harmful, its cooldown over.
pub(in crate::entities) fn heals_now(mob: &Mob, item: &Item, tick: u64) -> bool {
    let Some(bottle) = item.top().bottle() else {
        return false;
    };
    let contents = bottle.contents();
    let doses = contents.doses();
    let cooldowns = &mob.fight.drink.cooldowns;
    !doses.iter().any(|dose| dose.step < 0)
        && doses
            .iter()
            .any(|dose| dose.stat == Stat::Health && dose.step > 0)
        && cooldowns.ready(Combination::of(contents), tick)
}
