//! Which abilities are done with something held that is broken, so do nothing
//! until it is repaired: marked on the bar and the Abilities page.

use shared::ability::Ability;
use shared::combat::Wielded;
use shared::item::Inventory;

/// Those whose weapon, launcher, shield or axe is broken. Attack counts
/// either hand's weapon; felling and kindling need only one axe that works.
pub(super) fn broken_abilities(carried: &Inventory) -> Vec<Ability> {
    let is_broken = |id| (carried.find(id)).is_some_and(|item| item.condition.is_broken());
    let hands = [false, true];
    let weapon = (hands.into_iter())
        .filter_map(|off| Wielded::item_of(carried, off))
        .any(is_broken);
    let launcher = (carried.held_launcher()).is_some_and(|held| is_broken(held.item.id));
    let shield = (carried.held_shield()).is_some_and(|shield| is_broken(shield.id));
    let axe = carried.holds_only_broken_axes();
    [
        (weapon, Ability::Attack),
        (launcher, Ability::RangedAttack),
        (shield, Ability::Defend),
        (shield, Ability::Bash),
        (axe, Ability::FellTree),
        (axe, Ability::CutKindling),
    ]
    .into_iter()
    .filter_map(|(broken, ability)| broken.then_some(ability))
    .collect()
}

#[cfg(test)]
mod tests;
