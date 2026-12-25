//! A held shield's hollow (shields plan PR 4): the darts it carries, as a
//! small grid of its own in the middle of the inventory screen, under the
//! belt's bag slots, shown only while a shield with one is held. Things go
//! in and out as with any grid (`GridOwner`), and Ranged Attack throws from
//! it when no dart is in hand (`shared::ranged::held`).

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Holder, Inventory};
use shared::item_form::ItemForm;

use super::Carried;
use super::panels::GridOwner;
use crate::dom::{Dom, GridShown};
use crate::widgets::UiId;

/// The hollow's grid on the clothes.
#[derive(Component)]
pub(super) struct HollowGrid;

/// Makes the clothes' hollow grid a grid that draws itself, of nothing until
/// a shield with a hollow is held.
pub(super) fn bind_hollow(new: Query<(Entity, &UiId), Added<UiId>>, mut commands: Commands) {
    for (entity, id) in &new {
        if id.parts() == ("clothes", "hollow_grid") {
            let owner = GridOwner {
                holder: Holder::Inside(Id::NOBODY),
            };
            (commands.entity(entity)).insert((HollowGrid, owner, GridShown::default()));
        }
    }
}

/// Points the hollow's grid at the held shield's hollow, and shows it only
/// while there is one.
pub(super) fn show_hollow(
    carried: Res<Carried>,
    mut grids: Query<&mut GridOwner, With<HollowGrid>>,
    new: Query<(), Added<HollowGrid>>,
    mut dom: Dom,
    mut shown: Local<Option<Option<Id>>>,
) {
    let shield = held_hollow(&carried.0);
    let holder = Holder::Inside(shield.unwrap_or(Id::NOBODY));
    for mut owner in &mut grids {
        if owner.holder != holder {
            owner.holder = holder;
        }
    }
    // The panel opened again starts with it hidden.
    if !new.is_empty() {
        *shown = None;
    }
    if *shown != Some(shield) && !grids.is_empty() {
        *shown = Some(shield);
        dom.set_flag("clothes/hollow", "hidden", shield.is_none());
    }
}

/// The held shield with a hollow, if any.
pub(super) fn held_hollow(carried: &Inventory) -> Option<Id> {
    carried
        .worn
        .iter()
        .find(|item| {
            matches!(item.form, Some(ItemForm::Shield(_)))
                && item.is_held()
                && item.container().is_some()
        })
        .map(|item| item.id)
}
