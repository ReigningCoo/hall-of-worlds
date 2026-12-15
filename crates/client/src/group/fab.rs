//! Group ▸ in the menu of choices (`common::FabMenu`), on another player's
//! character (`Player`): Invite, Promote and Remove, always in the same
//! places, greyed with the reason when they can't be asked for. The server
//! judges each as it does the Group panel's.

use bevy::prelude::*;
use shared::group::GroupAsk;
use shared::protocol::ClientMessage;

use crate::common::{
    FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing, OwnGroup, fab_slot,
};
use crate::connection::ToServer;

const GROUP: &str = "group";
const INVITE: &str = "group.invite";
const PROMOTE: &str = "group.promote";
const REMOVE: &str = "group.remove";

fn state(why_not: Option<&str>) -> FabState {
    why_not.map_or(FabState::Ready, |why| FabState::Unable(why.to_owned()))
}

/// Why Invite can't be asked for, if it can't.
fn invite_refused(group: &OwnGroup, id: shared::id::Id) -> Option<&'static str> {
    if group.has(id) {
        Some("Already in your group")
    } else if !group.leads() {
        Some("Only the leader invites")
    } else if group.full() {
        Some("The group is full")
    } else {
        None
    }
}

/// Why Promote and Remove can't be asked for, if they can't.
fn member_refused(group: &OwnGroup, id: shared::id::Id) -> Option<&'static str> {
    if !group.members.iter().any(|member| member.id == id) {
        Some("Not in your group")
    } else if !group.leads() {
        Some("Only the leader can")
    } else {
        None
    }
}

/// Offers Group ▸ on another player.
pub(super) fn offer_group(mut menu: ResMut<FabMenu>, group: Res<OwnGroup>) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Player)) else {
        return;
    };
    let FabThing::Creature(id) = target.thing else {
        return;
    };
    let icon = FabIcon::Icon("delapouite/meeple-group");
    menu.offer(FabItem::new(GROUP, icon, "Group", fab_slot::GROUP));
    let items = [
        (
            INVITE,
            "delapouite/shaking-hands",
            "Invite",
            invite_refused(&group, id),
        ),
        (
            PROMOTE,
            "lorc/laurel-crown",
            "Promote",
            member_refused(&group, id),
        ),
        (
            REMOVE,
            "delapouite/exit-door",
            "Remove",
            member_refused(&group, id),
        ),
    ];
    for (slot, (key, icon, label, refused)) in items.into_iter().enumerate() {
        let item = FabItem::new(key, FabIcon::Icon(icon), label, slot as u16);
        menu.offer(item.in_group(GROUP).with_state(state(refused)));
    }
}

/// Invite, Promote or Remove picked: asked of the server.
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    mut to_server: MessageWriter<ToServer>,
) {
    for chosen in chosen.read() {
        let FabThing::Creature(id) = chosen.target.thing else {
            continue;
        };
        let ask = match chosen.key.as_str() {
            INVITE => GroupAsk::Invite(chosen.target.name.clone()),
            PROMOTE => GroupAsk::Promote(id),
            REMOVE => GroupAsk::Remove(id),
            _ => continue,
        };
        to_server.write(ToServer(ClientMessage::Group(ask)));
    }
}

#[cfg(test)]
mod tests;
