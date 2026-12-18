//! Lock and Unlock in the menu of choices on one's own carried or worn item
//! (companions' home plan PR 2, owner 2026-12-17): a locked item can't be
//! traded, and a companion never swaps out one it wears by itself. Asked of
//! the server (`ClientMessage::LockItem`), which locks the whole stack and
//! answers with the inventory; shown at once.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::Carried;
use crate::common::{
    FabChosen, FabIcon, FabItem, FabItemPlace, FabMenu, FabTarget, FabThing, fab_slot,
};
use crate::connection::ToServer;

const LOCK: &str = "item.lock";
const UNLOCK: &str = "item.unlock";

/// The carried or worn item the menu is about, and whether it is locked.
fn own_item(target: &FabTarget) -> Option<(shared::id::Id, bool)> {
    let FabThing::Item(id) = target.thing else {
        return None;
    };
    match target.item_place()? {
        FabItemPlace::Carried | FabItemPlace::Worn => Some((id, target.item()?.locked)),
        _ => None,
    }
}

/// Offers Lock, or Unlock on a locked one.
pub(super) fn offer_lock(mut menu: ResMut<FabMenu>) {
    let Some((_, locked)) = menu.target().and_then(own_item) else {
        return;
    };
    let item = match locked {
        true => FabItem::new(
            UNLOCK,
            FabIcon::Icon("delapouite/padlock-open"),
            "Unlock",
            fab_slot::LOCK,
        ),
        false => FabItem::new(
            LOCK,
            FabIcon::Icon("delapouite/plain-padlock"),
            "Lock",
            fab_slot::LOCK,
        ),
    };
    menu.offer(item);
}

/// Lock or Unlock picked: shown at once, and asked of the server.
pub(super) fn lock_chosen(
    mut chosen: MessageReader<FabChosen>,
    mut carried: ResMut<Carried>,
    mut to_server: MessageWriter<ToServer>,
) {
    for chosen in chosen.read() {
        let locked = match chosen.key.as_str() {
            LOCK => true,
            UNLOCK => false,
            _ => continue,
        };
        let Some((item, _)) = own_item(&chosen.target) else {
            continue;
        };
        carried.0.set_locked(item, locked);
        to_server.write(ToServer(ClientMessage::LockItem { item, locked }));
    }
}
