//! What the Group panel's controls ask: the dropdown chooses who to invite,
//! Invite asks the server by their name, Promote, Remove and Cancel by the
//! row's member or invite, Leave leaves.

use bevy::prelude::*;
use shared::group::GroupAsk;
use shared::protocol::ClientMessage;

use super::state::{GroupPanel, Row};
use crate::connection::ToServer;
use crate::dom::{UiEvent, UiValue};

/// What a press or choice in the panel asks of the server, if anything.
pub(super) fn ask_of(
    panel: &mut GroupPanel,
    name: &str,
    index: Option<usize>,
    value: &UiValue,
) -> Option<GroupAsk> {
    let row = index.and_then(|at| panel.rows.get(at).copied());
    match (name, value, row) {
        ("who", UiValue::Choice { value, .. }, _) => {
            let at = value.parse::<usize>().ok();
            if let Some((id, _)) = at.and_then(|at| panel.invitable.get(at)) {
                panel.chosen = Some(*id);
            }
            None
        }
        ("invite", UiValue::Pressed, _) => {
            let chosen = (panel.invitable.iter()).find(|(id, _)| Some(*id) == panel.chosen);
            chosen.map(|(_, name)| GroupAsk::Invite(name.clone()))
        }
        ("promote", UiValue::Pressed, Some(Row::Member(id))) => Some(GroupAsk::Promote(id)),
        ("remove", UiValue::Pressed, Some(Row::Member(id))) => Some(GroupAsk::Remove(id)),
        ("cancel", UiValue::Pressed, Some(Row::Invited(id))) => Some(GroupAsk::Cancel(id)),
        ("leave", UiValue::Pressed, _) => Some(GroupAsk::Leave),
        _ => None,
    }
}

pub(super) fn read_events(
    mut events: MessageReader<UiEvent>,
    mut panel: ResMut<GroupPanel>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        let ("group", name) = event.id.parts() else {
            continue;
        };
        if let Some(ask) = ask_of(&mut panel, name, event.id.index(), &event.value) {
            to_server.write(ToServer(ClientMessage::Group(ask)));
        }
    }
}
