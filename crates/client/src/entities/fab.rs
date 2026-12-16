//! What a creature the menu of choices opened on is (`common::FabMenu`):
//! another player's character (`Player`), a mob that can be fought
//! (`Hostile`: every mob but the player's own companions and their group
//! mates', as there is no fighting players yet), one of the player's own
//! companions (`OwnCompanion`), and one of The Way Inn's folk to talk to
//! (`Talks`, `common::Occupied`).

use bevy::prelude::*;

use crate::common::{
    Companioned, FabCategories, FabCategory, FabMenu, FabThing, Occupied, Other, OwnGroup,
};

/// A menu just opened: the categories of each creature at the point.
pub(super) fn find_creatures(
    mut menu: ResMut<FabMenu>,
    others: Query<(&Other, Has<Occupied>, Option<&Companioned>)>,
    group: Res<OwnGroup>,
) {
    let Some(open) = menu.fresh_mut() else {
        return;
    };
    for thing in &mut open.things {
        let FabThing::Creature(id) = thing.thing else {
            continue;
        };
        let Some((other, occupied, companion)) = others.iter().find(|(o, ..)| o.id == id) else {
            continue;
        };
        add_categories(&mut thing.categories, other, companion, &group);
        if occupied {
            thing.categories.add(FabCategory::Talks);
        }
    }
}

/// A player, the player's own companion, a mate's (neither fought), or a mob.
pub(super) fn add_categories(
    categories: &mut FabCategories,
    other: &Other,
    companion: Option<&Companioned>,
    group: &OwnGroup,
) {
    if other.player {
        categories.add(FabCategory::Player);
        return;
    }
    let owner = companion.map(|c| c.companion.owner);
    if owner.is_some() && owner == group.me {
        categories.add(FabCategory::OwnCompanion);
    } else if !owner.is_some_and(|owner| group.members.iter().any(|m| m.id == owner)) {
        categories.add(FabCategory::Hostile);
    }
}

#[cfg(test)]
mod tests;
