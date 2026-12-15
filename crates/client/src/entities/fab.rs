//! What a creature the menu of choices opened on is (`common::FabMenu`):
//! another player's character (`Player`), a mob that can be fought
//! (`Hostile`: every mob, as there is no fighting players yet), and one of
//! The Way Inn's folk to talk to (`Talks`, `common::Occupied`).

use bevy::prelude::*;

use crate::common::{FabCategory, FabMenu, FabThing, Occupied, Other};

/// A menu just opened: the categories of each creature at the point.
pub(super) fn find_creatures(mut menu: ResMut<FabMenu>, others: Query<(&Other, Has<Occupied>)>) {
    let Some(open) = menu.fresh_mut() else {
        return;
    };
    for thing in &mut open.things {
        let FabThing::Creature(id) = thing.thing else {
            continue;
        };
        let Some((other, occupied)) = others.iter().find(|(other, _)| other.id == id) else {
            continue;
        };
        let categories = &mut thing.categories;
        categories.add(match other.player {
            true => FabCategory::Player,
            false => FabCategory::Hostile,
        });
        if occupied {
            categories.add(FabCategory::Talks);
        }
    }
}
