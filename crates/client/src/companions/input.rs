//! What the Companions panel asks: a row's stance, a hireling's script or
//! toggles (`script.rs`) or a pet's trick chosen,
//! a trick to train in (opening the bar, `tricks.rs`), Leave here or
//! Call go to the server for that companion; Dismiss asks first; Rename asks
//! for the name (`naming.rs`).

use bevy::prelude::*;
use shared::companion::CompanionAsk;
use shared::protocol::ClientMessage;

use super::state::CompanionsPanel;
use crate::common::companions::{OwnCompanions, stance_of};
use crate::connection::ToServer;
use crate::dom::{Dom, UiEvent, UiValue};

/// What a choice or press in a row asks of the server, if anything: nothing
/// when it already holds that stance.
pub(super) fn ask_of(
    rows: &[shared::id::Id],
    owned: &OwnCompanions,
    name: &str,
    index: Option<usize>,
    value: &UiValue,
) -> Option<CompanionAsk> {
    let who = *rows.get(index?)?;
    match (name, value) {
        ("stance", UiValue::Choice { value, .. }) => {
            let stance = stance_of(value)?;
            let now = owned.get(who).map(|one| one.companion.stance);
            (now != Some(stance)).then_some(CompanionAsk::Stance { who, stance })
        }
        ("trick", UiValue::Choice { value, .. }) => {
            let trick = super::tricks::trick_of(value)?;
            let now = owned.get(who).map(|one| one.companion.trick);
            (now != Some(trick)).then_some(CompanionAsk::Trick { who, trick })
        }
        ("train", UiValue::Choice { value, .. }) => {
            let trick = super::tricks::trick_of(value)??;
            Some(CompanionAsk::Train { who, trick })
        }
        ("script", UiValue::Choice { value, .. }) => {
            let script = super::script::script_of(value)?;
            let now = owned.get(who).map(|one| one.companion.script);
            (now != Some(script)).then_some(CompanionAsk::Script { who, script })
        }
        (name, UiValue::Flag(on)) => super::script::toggle_ask(owned.get(who)?, name, *on),
        ("leave", UiValue::Pressed) => Some(CompanionAsk::Leave(who)),
        ("call", UiValue::Pressed) => Some(CompanionAsk::Call(who)),
        _ => None,
    }
}

pub(super) fn read_events(
    mut events: MessageReader<UiEvent>,
    mut naming: ResMut<super::naming::Naming>,
    mut panel: ResMut<CompanionsPanel>,
    mut owned: ResMut<OwnCompanions>,
    mut to_server: MessageWriter<ToServer>,
    (mut bars, time, mut sheets): (
        MessageWriter<crate::common::ProgressAsk>,
        Res<Time>,
        MessageWriter<crate::common::companions::OpenCompanionSheet>,
    ),
    mut dom: Dom,
) {
    for event in events.read() {
        let ("companions", name) = event.id.parts() else {
            continue;
        };
        let ask = match (name, &event.value) {
            ("dismiss", UiValue::Pressed) => {
                ask_dismiss(&mut panel, &owned, event.id.index(), &mut dom);
                None
            }
            ("sheet", UiValue::Pressed) => {
                let index = event.id.index();
                if let Some(&who) = index.and_then(|index| panel.rows.get(index)) {
                    sheets.write(crate::common::companions::OpenCompanionSheet(who));
                }
                None
            }
            ("rename", UiValue::Pressed) => {
                let index = event.id.index();
                if let Some(&who) = index.and_then(|index| panel.rows.get(index)) {
                    naming.rename(who);
                }
                None
            }
            ("really_dismiss", UiValue::Pressed) => {
                dom.set_flag("companions/asking", "hidden", true);
                panel.dismissing.take().map(CompanionAsk::Dismiss)
            }
            ("keep", UiValue::Pressed) | ("asking", UiValue::Dismissed) => {
                dom.set_flag("companions/asking", "hidden", true);
                panel.dismissing = None;
                None
            }
            _ => ask_of(&panel.rows, &owned, name, event.id.index(), &event.value),
        };
        if let Some(ask) = ask {
            if let Some(bar) = super::tricks::train_bar(&ask, &owned, time.elapsed_secs_f64()) {
                bars.write(bar);
                // Back to "Train..." while the session runs.
                panel.dirty = true;
            }
            // Held here at once, so another ticked before the answer is asked
            // for with this one. (Quietly: the box shows it already.)
            if let CompanionAsk::Toggles { who, toggles } = &ask {
                (owned.bypass_change_detection()).set_toggles(*who, *toggles);
            }
            to_server.write(ToServer(ClientMessage::Companion(ask)));
        }
    }
}

/// Dismiss pressed on row `index`: asks first whether to let it go.
fn ask_dismiss(
    panel: &mut CompanionsPanel,
    owned: &OwnCompanions,
    index: Option<usize>,
    dom: &mut Dom,
) {
    let Some(who) = index.and_then(|index| panel.rows.get(index).copied()) else {
        return;
    };
    let Some(one) = owned.get(who) else {
        return;
    };
    panel.dismissing = Some(who);
    dom.set_text("companions/question", dismiss_question(one));
    dom.set_flag("companions/asking", "hidden", false);
}

/// What Dismiss asks: a hireling leaves with what it was given, and the
/// share it is owed, a pet goes free.
pub(super) fn dismiss_question(one: &shared::companion::Owned) -> String {
    let name = &one.companion.name;
    let owed = one.companion.owed_share;
    match one.companion.kind.is_hireling() {
        true if owed > 0 => format!(
            "Dismiss {name}? You pay the {owed} copper you owe them, and they leave you, \
             keeping what you gave them."
        ),
        true => format!("Dismiss {name}? They leave you, keeping what you gave them."),
        false => format!("Let {name} go? They go free and won't come back."),
    }
}
