//! A better weapon (mob combat abilities plan PR 7): one for hand to hand
//! (a blade or a blunt weapon) doing more than what it holds now in its
//! hands (`combat::ideal_damage`, by its Strength), that it can lift and
//! use (`suited::works_for`) and can take in hand letting go of nothing but
//! a weapon. A mob holding what it shoots with wants none.

use shared::combat::{Weapon, ideal_damage};
use shared::item::Item;
use shared::sheet::Sheet;

use super::super::suited::works_for;
use super::have::{Have, put_on};

/// How much more a weapon must do, in percent, to be worth changing for:
/// near enough the same isn't. Claude's first guess.
pub(super) const BETTER_BY: u64 = 10;

/// Whether `item` is a better weapon for a mob having `have`.
pub(super) fn better_weapon(have: &Have, item: &Item) -> bool {
    if have.shooting || !is_hand_weapon(item) {
        return false;
    }
    let Some(new) = Weapon::of(item) else {
        return false;
    };
    if !works_for(item, have.attributes) || !liftable(have, item) {
        return false;
    }
    let strength = have.attributes.strength;
    let own = ideal_damage(&have.wielded.main, strength).average;
    let theirs = ideal_damage(&new, strength).average;
    if theirs * 100 <= own * (100 + BETTER_BY) {
        return false;
    }
    match put_on(&have.dressed(), item.clone()) {
        Ok((_, off)) => off.iter().all(is_hand_weapon),
        Err(_) => false,
    }
}

/// A weapon for hand to hand: a blade or a blunt weapon.
pub(super) fn is_hand_weapon(item: &Item) -> bool {
    item.kind.blade_family().is_some() || item.kind.blunt_family().is_some()
}

/// Whether it can carry `item` as well as what it wears without being
/// burdened (past half of what it can carry: `Sheet::load`), its kind's
/// plain sheet being near enough, as when it was given its gear.
fn liftable(have: &Have, item: &Item) -> bool {
    let kind = have.kind;
    let lifting = Sheet::new(kind).capacity(kind.def().size) / 2;
    let worn: u32 = have.worn.iter().map(Item::total_weight).sum();
    worn + item.total_weight() <= lifting
}
