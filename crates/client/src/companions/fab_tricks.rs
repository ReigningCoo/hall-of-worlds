//! Tricks ▸ in the menu of choices on one of the player's own pets
//! (companions plan PR 9): every trick it knows and No trick, the one it is
//! doing greyed; offered only once it knows one.

use bevy::prelude::*;
use shared::companion::{CompanionAsk, CompanionKind, Trick};
use shared::protocol::ClientMessage;

use super::tricks::{trick_icon, trick_of, trick_value};
use crate::common::companions::OwnCompanions;
use crate::common::fab_slot;
use crate::common::{FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing};
use crate::connection::ToServer;

const TRICKS: &str = "companion.trick";

/// The menu key for a trick, or none.
pub(super) fn trick_key(trick: Option<Trick>) -> String {
    format!("{TRICKS}.{}", trick_value(trick))
}

/// Tricks ▸'s items for a pet knowing `known` and doing `now`.
pub(super) fn trick_items(known: &[Trick], now: Option<Trick>) -> Vec<FabItem> {
    let none = (None, "sbed/cancel", "No trick");
    let tricks = (known.iter()).map(|&trick| (Some(trick), trick_icon(trick), trick.name()));
    (std::iter::once(none).chain(tricks).enumerate())
        .map(|(slot, (trick, icon, name))| {
            let item = FabItem::new(trick_key(trick), FabIcon::Icon(icon), name, slot as u16);
            let state = match trick == now {
                true => FabState::Unable("Doing it already".to_owned()),
                false => FabState::Ready,
            };
            item.in_group(TRICKS).with_state(state)
        })
        .collect()
}

/// Offers Tricks ▸ on one of the player's own pets that knows a trick.
pub(super) fn offer_tricks(mut menu: ResMut<FabMenu>, owned: Res<OwnCompanions>) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::OwnCompanion)) else {
        return;
    };
    let FabThing::Creature(id) = target.thing else {
        return;
    };
    let Some(one) = owned
        .get(id)
        .filter(|one| one.companion.kind == CompanionKind::Pet)
    else {
        return;
    };
    if one.companion.tricks.is_empty() {
        return;
    }
    let icon = FabIcon::Icon("lorc/paw");
    menu.offer(FabItem::new(TRICKS, icon, "Tricks", fab_slot::TRICKS));
    for item in trick_items(&one.companion.tricks, one.companion.trick) {
        menu.offer(item);
    }
}

/// A trick picked: asked of the server, which checks it knows it.
pub(super) fn take_trick(
    mut chosen: MessageReader<FabChosen>,
    mut to_server: MessageWriter<ToServer>,
) {
    for chosen in chosen.read() {
        let FabThing::Creature(who) = chosen.target.thing else {
            continue;
        };
        let Some(value) = chosen.key.strip_prefix("companion.trick.") else {
            continue;
        };
        let Some(trick) = trick_of(value) else {
            continue;
        };
        let ask = CompanionAsk::Trick { who, trick };
        to_server.write(ToServer(ClientMessage::Companion(ask)));
    }
}
