//! The answer: Choose Place starts choosing where on the map (or sets it
//! where the menu of choices chose, `here`), Cancel or a press outside
//! closes it.

use bevy::prelude::*;

use super::SetPanel;
use crate::dom::{UiEvent, UiValue};
use crate::traps::asks::TrapPicked;
use crate::traps::choosing::Choosing;

pub(in crate::traps) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    mut panel: ResMut<SetPanel>,
    mut choosing: ResMut<Choosing>,
    mut picked: MessageWriter<TrapPicked>,
) {
    for event in events.read() {
        let ("set_trap", name) = event.id.parts() else {
            continue;
        };
        match (&event.value, name) {
            (UiValue::Choice { index, .. }, "what") => panel.chosen = *index,
            (UiValue::Choice { index, .. }, "after") => panel.after = *index,
            (UiValue::Pressed, "place") => {
                if let Some(choice) = panel.choices.get(panel.chosen) {
                    let after = panel.after.checked_sub(1).and_then(|i| panel.afters.get(i));
                    *choosing = Choosing::Set {
                        item: choice.item,
                        after: after.copied(),
                    };
                    if let Some((x, y)) = panel.here {
                        picked.write(TrapPicked { x, y });
                    }
                }
                close(&mut panel);
            }
            (UiValue::Pressed, "cancel") | (UiValue::Dismissed, _) => close(&mut panel),
            _ => {}
        }
    }
}

/// Closes it, forgetting what the menu of choices chose.
fn close(panel: &mut SetPanel) {
    panel.open = false;
    panel.here = None;
    panel.link = None;
}
