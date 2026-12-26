//! Esc on a question (a `dialog` that isn't `modal`) closes it as a press outside it
//! does, before the system menu or anything under it sees the key. The menus' own
//! (`MENU_DEPTH` up) are the system menu's to close.

use bevy::input::InputSystems;
use bevy::prelude::*;

use super::input::DomInput;
use super::parts::{ControlOf, Element};
use super::tag::Tag;
use crate::common::FabSystems;
use crate::widgets::{ButtonPressed, MENU_DEPTH, ShownLayers, layer_z};

/// Where Esc closes the question in front (`PreUpdate`): what else takes Esc from
/// play goes `.after` it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DismissByEscape;

pub(super) fn add(app: &mut App) {
    app.add_systems(
        PreUpdate,
        // Once a text box or a dropdown in it has had the key.
        dismiss_by_escape
            .in_set(DismissByEscape)
            .after(InputSystems)
            .after(DomInput::Send)
            .before(FabSystems::Use)
            .before(DomInput::Front),
    );
}

/// The layers of every surface, with what each is of.
type Layers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ControlOf,
        &'static GlobalZIndex,
        &'static InheritedVisibility,
    ),
>;

/// Esc with a question on show and nothing over it: a press outside it. One that
/// `stays` leaves the key be.
fn dismiss_by_escape(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    layers: Layers,
    shown: ShownLayers,
    elements: Query<&Element>,
    mut pressed: MessageWriter<ButtonPressed>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    let is_question = |holder: Entity| {
        elements.get(holder).is_ok_and(|element| {
            let attrs = &element.attrs;
            element.tag == Tag::Dialog && !attrs.has("modal") && !attrs.has("stays")
        })
    };
    let front = layers.iter().find(|(_, holder, z, visible)| {
        visible.get() && z.0 < layer_z(MENU_DEPTH) && is_question(holder.0) && !shown.cover(z.0)
    });
    if let Some((layer, ..)) = front {
        keys.clear_just_pressed(KeyCode::Escape);
        pressed.write(ButtonPressed(layer));
    }
}

#[cfg(test)]
mod tests;
