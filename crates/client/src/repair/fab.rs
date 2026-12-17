//! Repair (or Clean, for crafting tools) in the menu of choices on an item
//! (FAB menu on items PR 1, owner 2026-12-17): offered when the character
//! knows the Repair ability and the item is one that wears, carried, worn
//! or lying in reach; greyed when it is at its best or out of reach.
//! Picking it opens the Repair panel with the item chosen (`OpenRepair`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::durability::{Method, method, needs_repair};
use shared::item::Item;

use super::OpenRepair;
use crate::character::CharacterSheet;
use crate::common::{
    FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabTarget, FabThing, fab_slot,
};
use crate::inventory::{Carried, GroundInReach};

const KEY: &str = "item.repair";

/// The item the menu is about as it is now: a carried one's from what is
/// carried, else the menu's copy; the top of a stack, as the panel lists it.
fn item_now<'a>(target: &'a FabTarget, carried: &'a Carried) -> Option<&'a Item> {
    let FabThing::Item(id) = target.thing else {
        return None;
    };
    let item = match target.item_place()?.is_own() {
        true => carried.0.find(id)?,
        false => target.item()?,
    };
    Some(item.top())
}

/// Offers Repair or Clean on an item carried, worn or lying in reach.
pub(super) fn offer_repair(
    mut menu: ResMut<FabMenu>,
    carried: Res<Carried>,
    sheet: Res<CharacterSheet>,
    ground: Res<GroundInReach>,
) {
    let Some(target) = menu.target() else {
        return;
    };
    let own = target.has(FabCategory::OwnItem);
    if !(own || target.has(FabCategory::GroundItem))
        || !Ability::Repair.is_known(carried.0.creature, &sheet.0)
    {
        return;
    }
    let Some(item) = item_now(target, &carried) else {
        return;
    };
    let Some(how) = method(item) else {
        return;
    };
    let in_reach = own || ground.0.iter().any(|lying| lying.id == item.id);
    let state = if !in_reach {
        FabState::Unable("Out of reach".to_owned())
    } else if !needs_repair(item) {
        FabState::Unable("Nothing to repair".to_owned())
    } else {
        FabState::Ready
    };
    let label = match how {
        Method::Clean => "Clean",
        _ => "Repair",
    };
    let icon = FabIcon::Icon("lorc/hammer-nails");
    let offered = FabItem::new(KEY, icon, label, fab_slot::REPAIR);
    menu.offer(offered.with_state(state));
}

/// Picking it opens the Repair panel on the item.
pub(super) fn repair_chosen(
    mut chosen: MessageReader<FabChosen>,
    carried: Res<Carried>,
    mut open: MessageWriter<OpenRepair>,
) {
    for chosen in chosen.read().filter(|c| c.key == KEY) {
        if let Some(item) = item_now(&chosen.target, &carried) {
            open.write(OpenRepair {
                item: Some(item.id),
            });
        }
    }
}
