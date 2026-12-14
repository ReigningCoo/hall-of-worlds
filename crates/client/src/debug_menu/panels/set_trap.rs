//! The Set Trap Here panel (traps plan PR 11): a trap or trigger of any kind
//! and a safety, and Set, putting it under the player as the generators would
//! (theirs to meet, known to them): step off and back on to set it off.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, DevSafety, DevTraps};
use shared::trap::{Device, TrapPiece, TriggerItem};

use crate::connection::ToServer;
use crate::dom::{Dom, Template};
use crate::html;
use crate::widgets::{ButtonPressed, DropdownChosen, UiId};

/// Its form, for the debug API.
pub(super) const FORM: &str = "debug.set_trap";

/// What the panel will set: by place in its dropdowns' lists.
#[derive(Resource, Default)]
struct SetTrapOrder {
    piece: usize,
    /// 0 for none, else `DevSafety::ALL`'s one after.
    safety: usize,
}

/// Which of the panel's parts it is.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(in crate::debug_menu) enum SetTrapPart {
    Piece,
    Safety,
    Set,
}

/// The panel's contents, as markup; `start_panel` fills the dropdowns.
pub(super) static SET_TRAP_HERE: Template = html!(
    "debug_menu.set_trap",
    r#"
<form id="debug.set_trap">
  <panel id="panel" moveable>
    <span nowrap valign="middle">
      <label for="piece">Trap</label>
      <select id="piece" width="170"><option>Snare</option></select>
      <label for="safety">Safety</label>
      <select id="safety" width="120"><option>None</option></select>
      <button id="set">Set</button>
    </span>
  </panel>
</form>
"#
);

/// Every piece offered, in the dropdown's order: devices, then triggers.
fn pieces() -> Vec<TrapPiece> {
    let devices = Device::ALL.iter().map(|&d| TrapPiece::Device(d));
    let triggers = TriggerItem::ALL.iter().map(|&t| TrapPiece::Trigger(t));
    devices.chain(triggers).collect()
}

/// Adds the panel's systems to the debug menu's plugin.
pub(in crate::debug_menu) fn add_set_trap_panel(app: &mut App) {
    app.init_resource::<SetTrapOrder>()
        .add_systems(Update, (start_panel, choose, press_set).chain());
}

/// What a built part is known by, from its id.
pub(super) fn bind(bound: &mut EntityCommands, id: &UiId) {
    let part = match id.parts().1 {
        "piece" => SetTrapPart::Piece,
        "safety" => SetTrapPart::Safety,
        "set" => SetTrapPart::Set,
        _ => return,
    };
    bound.insert(part);
}

/// A panel opening gets its choices, set to what was chosen last.
fn start_panel(
    new: Query<&SetTrapPart, Added<SetTrapPart>>,
    order: Res<SetTrapOrder>,
    mut dom: Dom,
) {
    for part in &new {
        let (name, options, chosen) = match part {
            SetTrapPart::Piece => {
                let names = pieces().into_iter().map(|piece| piece.name().to_owned());
                ("piece", names.collect::<Vec<_>>(), order.piece)
            }
            SetTrapPart::Safety => {
                let names = DevSafety::ALL.iter().map(|safety| safety.name().to_owned());
                let names = std::iter::once("None".to_owned()).chain(names);
                ("safety", names.collect(), order.safety)
            }
            SetTrapPart::Set => continue,
        };
        let id = format!("{FORM}/{name}");
        // Each choice's value is its place in the list.
        let options = options.into_iter().enumerate();
        dom.set_options(&id, options.map(|(at, name)| (at.to_string(), name)));
        dom.set(&id, "value", &chosen.to_string());
    }
}

fn choose(
    mut chosen: MessageReader<DropdownChosen>,
    parts: Query<&SetTrapPart>,
    mut order: ResMut<SetTrapOrder>,
) {
    for &DropdownChosen(dropdown, index) in chosen.read() {
        match parts.get(dropdown) {
            Ok(SetTrapPart::Piece) => order.piece = index,
            Ok(SetTrapPart::Safety) => order.safety = index,
            _ => {}
        }
    }
}

/// Set asks the server for the trap under the player.
fn press_set(
    mut pressed: MessageReader<ButtonPressed>,
    parts: Query<&SetTrapPart>,
    order: Res<SetTrapOrder>,
    mut to_server: MessageWriter<ToServer>,
) {
    for press in pressed.read() {
        if parts.get(press.0) != Ok(&SetTrapPart::Set) {
            continue;
        }
        let Some(&piece) = pieces().get(order.piece) else {
            continue;
        };
        let safety = order
            .safety
            .checked_sub(1)
            .and_then(|at| DevSafety::ALL.get(at));
        let ask = DevTraps::SetHere {
            piece,
            safety: safety.copied(),
        };
        to_server.write(ToServer(ClientMessage::DevTraps(ask)));
    }
}

#[cfg(test)]
mod tests;
