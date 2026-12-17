//! Whether a thing on the ground is worth taking to a mob (mob combat
//! abilities plan PR 7): food and coins by their kind, as before; a weapon,
//! armour or shield only when better than its own (`weapon`, `armour`); a
//! potion it would drink, while it carries few; ammunition for what it
//! shoots, its own spent arrows too, while it is running short. Never a
//! quest item.

use shared::behaviour::Desire;
use shared::herb::Stat;
use shared::item::Item;

use super::armour::better_armour;
use super::have::Have;
use super::weapon::better_weapon;

/// It keeps up to this many bottles of potions.
pub(super) const KEEP_POTIONS: u32 = 3;
/// It takes ammunition while it has fewer than this left to shoot.
pub(super) const ENOUGH_AMMO: u32 = 40;

/// Whether `item` is worth taking for `desire` to a mob having `have`.
pub(super) fn worth_it(have: &Have, desire: Desire, item: &Item) -> bool {
    if !desire.wants(item.kind) || item.holds_quest_item() {
        return false;
    }
    match desire {
        Desire::Food | Desire::Coins => true,
        Desire::Weapons => better_weapon(have, item),
        Desire::Armour => better_armour(have, item),
        Desire::Potions => potion_to_keep(have, item),
        Desire::Ammo => ammo_for(have, item),
    }
}

/// What `item` would be worth taking for to a hireling having `have`,
/// whatever its race desires (companions plan PR 13: offered by its owner
/// in a trade): a better weapon, armour or shield, a potion it would drink,
/// ammunition for what it shoots.
pub(in crate::entities) fn worth_to_companion(have: &Have, item: &Item) -> Option<Desire> {
    const GEAR: [Desire; 4] = [
        Desire::Weapons,
        Desire::Armour,
        Desire::Potions,
        Desire::Ammo,
    ];
    wanted_for(have, &GEAR, item)
}

/// The first of `desires` that `item` is worth taking for, if any.
pub(super) fn wanted_for(have: &Have, desires: &[Desire], item: &Item) -> Option<Desire> {
    (desires.iter().copied()).find(|&desire| worth_it(have, desire, item))
}

/// A potion it would drink: Health for anyone, Mana only for a caster, and
/// nothing harmful in it (as `choice`'s drinking), while it carries fewer
/// than `KEEP_POTIONS`.
fn potion_to_keep(have: &Have, item: &Item) -> bool {
    if have.potions >= KEEP_POTIONS {
        return false;
    }
    let Some(bottle) = item.top().bottle() else {
        return false;
    };
    let doses = bottle.contents().doses();
    let gives = |stat: Stat| doses.iter().any(|dose| dose.stat == stat && dose.step > 0);
    !doses.iter().any(|dose| dose.step < 0)
        && (gives(Stat::Health) || (have.caster && gives(Stat::Mana)))
}

/// Ammunition for what it shoots, while it has fewer than `ENOUGH_AMMO`.
fn ammo_for(have: &Have, item: &Item) -> bool {
    have.shoots
        .is_some_and(|(form, left)| left < ENOUGH_AMMO && form.takes(item))
}
