//! The player's presses: a tab chosen, an item chosen by its name (a click
//! or a tap), and Repair or Clean, which asks the server to mend the item
//! chosen (`UseAbility { Repair, target }`), checked first as the server
//! will check it; with a hireling as the Worker, it is asked to mend it
//! (`CompanionAsk::Work`), or its own things. The server's answer is followed: the wind-up (with its
//! progress bar, `abilities`' `wind_up_bar.rs`) holds the button greyed
//! until it lands or is called off.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::companion::Task;
use shared::protocol::{ClientMessage, ServerMessage};

use super::panel::{ASK_WAIT, RepairPanel, Tab};
use crate::connection::{FromServer, ToServer};
use crate::craft_panel::{Workers, work_ask};
use crate::dom::{UiEvent, UiValue};

/// Tabs, choosing and Repair.
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    (mut panel, mut workers): (ResMut<RepairPanel>, ResMut<Workers>),
    time: Res<Time>,
    mut to_server: MessageWriter<ToServer>,
) {
    let now = time.elapsed_secs_f64();
    for event in events.read() {
        let (form, name) = event.id.parts();
        if form != "repair" || workers.press(event, "repair") {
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
            ("go", UiValue::Pressed) if workers.of("repair").is_some() => {
                let (Some(who), Some(item)) = (workers.of("repair"), panel.chosen) else {
                    continue;
                };
                let task = Task::Repair { item: Some(item) };
                to_server.write(ToServer(work_ask(who, None, task)));
            }
            ("own", UiValue::Pressed) => {
                let Some(who) = workers.of("repair") else {
                    continue;
                };
                let task = Task::Repair { item: None };
                to_server.write(ToServer(work_ask(who, None, task)));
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
/// called off, or the player is welcomed again or killed.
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
            // Whatever was under way went with the connection, or the life.
            ServerMessage::Welcome { .. } | ServerMessage::Killed { .. } => {
                panel.busy = false;
                panel.asked_until = 0.0;
            }
            _ => {}
        }
    }
}
