//! What the Save Area panel's box, dropdown, buttons and requester do.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, SavedAreaAsk};

use super::save_area::{FORM, SIZES, SaveAreaForm};
use super::saved_areas::{SavedAreaNames, ask_for_list, keep_saved_area_names};
use crate::common::{CurrentDungeon, GameView};
use crate::connection::ToServer;
use crate::dom::{Dom, UiEvent, UiValue};
use crate::widgets::{TextBox, UiId};

/// Adds the panel's form and systems, and the Saved Areas known (for Dev
/// Area's too), to the debug menu's plugin.
pub(in crate::debug_menu) fn add_save_area_panel(app: &mut App) {
    app.init_resource::<SaveAreaForm>()
        .init_resource::<SavedAreaNames>()
        .add_systems(
            Update,
            (
                keep_saved_area_names,
                start_save_area_panel,
                answer_save_area,
                show_save_area,
            )
                .chain(),
        );
}

/// A panel opening shows the form as it was left, and asks which Saved
/// Areas there are, so a name already used is asked about.
fn start_save_area_panel(
    mut boxes: Query<(&UiId, &mut TextBox), Added<UiId>>,
    form: Res<SaveAreaForm>,
    mut dom: Dom,
    mut to_server: MessageWriter<ToServer>,
) {
    for (id, mut text_box) in &mut boxes {
        if id.parts() == (FORM, "name") {
            text_box.text = form.name.clone();
            let at = SIZES.iter().position(|&size| size == form.size);
            dom.set(
                &format!("{FORM}/size"),
                "value",
                &at.unwrap_or(2).to_string(),
            );
            ask_for_list(&mut to_server);
        }
    }
}

/// Follows the name and size, and Save, Save Over and Cancel.
fn answer_save_area(
    mut events: MessageReader<UiEvent>,
    mut form: ResMut<SaveAreaForm>,
    names: Res<SavedAreaNames>,
    mut dom: Dom,
    mut to_server: MessageWriter<ToServer>,
) {
    let asking = format!("{FORM}/asking");
    for event in events.read() {
        let (FORM, part) = event.id.parts() else {
            continue;
        };
        match (part, &event.value) {
            ("name", UiValue::Text(text)) => form.name = text.clone(),
            ("size", UiValue::Choice { index, .. }) => {
                form.size = SIZES.get(*index).copied().unwrap_or(form.size);
            }
            ("save", UiValue::Pressed) if form.is_good() => {
                let name = form.name.trim();
                if names.has(name) {
                    let question = format!("Save over {name}?");
                    dom.set_text(&format!("{FORM}/question"), question);
                    dom.set_flag(&asking, "hidden", false);
                } else {
                    save(&form, false, &mut to_server);
                }
            }
            ("overwrite", UiValue::Pressed) => {
                dom.set_flag(&asking, "hidden", true);
                save(&form, true, &mut to_server);
            }
            ("keep", UiValue::Pressed) | ("asking", UiValue::Dismissed) => {
                dom.set_flag(&asking, "hidden", true);
            }
            _ => {}
        }
    }
}

/// Asks the server to save where the player is as the name given.
fn save(form: &SaveAreaForm, overwrite: bool, to_server: &mut MessageWriter<ToServer>) {
    let ask = SavedAreaAsk::Save {
        name: form.name.trim().to_owned(),
        size: form.size,
        overwrite,
    };
    to_server.write(ToServer(ClientMessage::DevSavedArea(ask)));
}

/// Save needs a good name (the box's edge says a bad one), and the size is
/// only for a square of wilderness.
fn show_save_area(
    form: Res<SaveAreaForm>,
    mut boxes: Query<(&UiId, &mut TextBox)>,
    fresh: Query<&UiId, Added<UiId>>,
    view: Res<State<GameView>>,
    dungeon: Res<CurrentDungeon>,
    mut dom: Dom,
    mut shown: Local<Option<bool>>,
) {
    let opened = fresh.iter().any(|id| id.parts().0 == FORM);
    if opened {
        *shown = None;
    }
    // Not open: all of it is said once it is.
    if !boxes.iter().any(|(id, _)| id.parts() == (FORM, "name")) {
        return;
    }
    let wild = *view.get() == GameView::Dungeon && dungeon.is_wilderness();
    if *shown != Some(wild) {
        dom.set_flag(&format!("{FORM}/size_row"), "hidden", !wild);
        *shown = Some(wild);
    }
    if !(opened || form.is_changed()) {
        return;
    }
    dom.set_flag(&format!("{FORM}/save"), "disabled", !form.is_good());
    let wrong = !form.name.is_empty() && !form.is_good();
    for (id, mut text_box) in &mut boxes {
        if id.parts() == (FORM, "name") && text_box.error != wrong {
            text_box.error = wrong;
        }
    }
}
