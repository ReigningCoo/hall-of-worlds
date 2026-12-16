//! What the Companions panel's dropdowns ask: a row's stance chosen goes to
//! the server for that companion.

use bevy::prelude::*;
use shared::companion::CompanionAsk;
use shared::protocol::ClientMessage;

use super::state::CompanionsPanel;
use crate::common::companions::{OwnCompanions, stance_of};
use crate::connection::ToServer;
use crate::dom::{UiEvent, UiValue};

/// What a choice in a row asks of the server, if anything: nothing when it
/// already holds that stance.
pub(super) fn ask_of(
    rows: &[shared::id::Id],
    owned: &OwnCompanions,
    name: &str,
    index: Option<usize>,
    value: &UiValue,
) -> Option<CompanionAsk> {
    let who = *rows.get(index?)?;
    let ("stance", UiValue::Choice { value, .. }) = (name, value) else {
        return None;
    };
    let stance = stance_of(value)?;
    let now = owned.get(who).map(|one| one.companion.stance);
    (now != Some(stance)).then_some(CompanionAsk::Stance { who, stance })
}

pub(super) fn read_events(
    mut events: MessageReader<UiEvent>,
    panel: Res<CompanionsPanel>,
    owned: Res<OwnCompanions>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        let ("companions", name) = event.id.parts() else {
            continue;
        };
        let ask = ask_of(&panel.rows, &owned, name, event.id.index(), &event.value);
        if let Some(ask) = ask {
            to_server.write(ToServer(ClientMessage::Companion(ask)));
        }
    }
}
