//! Invited to a group (`GroupNews::Invited`): a requester saying who, with
//! Allow and Deny. Deny, or a press outside, tells them no. It goes by itself
//! if the invite is cancelled or lapses (`GroupNews::Uninvited`).

use bevy::prelude::*;
use shared::group::GroupAsk;
use shared::id::Id;
use shared::protocol::ClientMessage;

use super::markup::ASKED;
use super::state::Asked;
use crate::connection::ToServer;
use crate::dom::{Dom, UiEvent, UiValue, document, top_strip};

pub(super) fn spawn_asked(mut commands: Commands) {
    commands.spawn(document(&ASKED)).insert(top_strip());
}

/// Shows the requester while an invite waits, saying who.
pub(super) fn show_asked(asked: Res<Asked>, mut dom: Dom, mut shown: Local<Option<Id>>) {
    let now = asked.0.as_ref().map(|(by, _)| *by);
    if *shown == now {
        return;
    }
    if let Some((_, name)) = &asked.0 {
        dom.set_text(
            "group_asked/who",
            format!("{name} invites you to their group."),
        );
    }
    dom.set_flag("group_asked/dialog", "hidden", now.is_none());
    *shown = now;
}

/// Allow or Deny (or a press outside, which denies) answers the invite.
pub(super) fn answer_asked(
    mut events: MessageReader<UiEvent>,
    mut asked: ResMut<Asked>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        let ("group_asked", name) = event.id.parts() else {
            continue;
        };
        let allow = match (&event.value, name) {
            (UiValue::Pressed, "allow") => true,
            (UiValue::Pressed, "deny") | (UiValue::Dismissed, _) => false,
            _ => continue,
        };
        if let Some((by, _)) = asked.0.take() {
            let ask = GroupAsk::Answer { by, allow };
            to_server.write(ToServer(ClientMessage::Group(ask)));
        }
    }
}
