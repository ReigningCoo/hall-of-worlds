//! The player's presses: a tab chosen, an item chosen by its name (a click
//! or a tap), and Repair or Clean, which asks the server to mend the item
//! chosen (`UseAbility { Repair, target }`), checked first as the server
//! will check it. The server's answer is followed: the wind-up (with its
//! progress bar, `abilities`' `wind_up_bar.rs`) holds the button greyed
//! until it lands or is called off.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::protocol::{ClientMessage, ServerMessage};

use super::panel::{ASK_WAIT, RepairPanel, Tab};
use crate::connection::{FromServer, ToServer};
use crate::dom::{UiEvent, UiValue};

/// Tabs, choosing and Repair.
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    mut panel: ResMut<RepairPanel>,
    time: Res<Time>,
    mut to_server: MessageWriter<ToServer>,
) {
    let now = time.elapsed_secs_f64();
    for event in events.read() {
        let (form, name) = event.id.parts();
        if form != "repair" {
            continue;
        }
        match (name, &event.value) {
            ("tabs", UiValue::Choice { index, .. }) => {
                panel.tab = Tab::ALL[(*index).min(Tab::ALL.len() - 1)];
                panel.redraw = true;
            }
            ("choose", UiValue::Pressed) => {
                let row = event.id.index().and_then(|at| panel.rows.get(at));
                panel.chosen = row.map(|row| row.id);
            }
            ("go", UiValue::Pressed) => {
                let ready = (panel.details.as_ref())
                    .filter(|details| details.refused.is_none())
                    .map(|details| details.item);
                let Some(item) = ready.filter(|_| !panel.waiting(now)) else {
                    continue;
                };
                to_server.write(ToServer(ClientMessage::UseAbility {
                    ability: Ability::Repair,
                    target: Some(item),
                }));
                panel.asked_until = now + ASK_WAIT;
            }
            _ => {}
        }
    }
}

/// Follows the server: Repair begun holds the button until it lands or is
/// called off.
pub(super) fn follow_repair(
    mut from_server: MessageReader<FromServer>,
    mut panel: ResMut<RepairPanel>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::AbilityStarted {
                who: None,
                ability: Ability::Repair,
                ..
            } => {
                panel.busy = true;
                panel.asked_until = 0.0;
            }
            ServerMessage::AbilityLanded { who: None, .. } if panel.busy => {
                panel.busy = false;
            }
            _ => {}
        }
    }
}
