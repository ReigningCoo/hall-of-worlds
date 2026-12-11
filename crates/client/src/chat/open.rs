//! Opening and closing: Enter (Chat) or `/` (Chat Command, which starts the
//! line with `/`) open the panel with the keyboard in its box; the Chat button
//! opens or closes it, as does the panel's close button; a tab chosen is read,
//! and the button beside the tabs closes the conversation chosen. An item
//! dropped on the box (written in at its caret by `widgets`) gives it the
//! keyboard, so Enter sends it.

use bevy::prelude::*;

use super::markup::SayBox;
use super::state::Chat;
use crate::common::{Action, DroppedOnText, Preferences};
use crate::dom::{UiEvent, UiValue};
use crate::widgets::{TextBox, TextFocus};

/// Opens or closes the panel, saving it only if it changes.
fn set_closed(preferences: &mut ResMut<Preferences>, closed: bool) {
    if preferences.chat.closed != closed {
        preferences.chat.closed = closed;
    }
}

pub(super) fn open_by_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut preferences: ResMut<Preferences>,
    mut focus: ResMut<TextFocus>,
    mut boxes: Query<(Entity, &mut TextBox), With<SayBox>>,
    mut chat: ResMut<Chat>,
) {
    let controls = &preferences.controls;
    let command = controls.just_pressed(&keys, Action::ChatCommand);
    if !command && !controls.just_pressed(&keys, Action::Chat) {
        return;
    }
    let Ok((entity, mut text_box)) = boxes.single_mut() else {
        return;
    };
    set_closed(&mut preferences, false);
    focus.0 = Some(entity);
    chat.by_key = true;
    if command {
        text_box.text = "/".into();
    }
}

pub(super) fn focus_on_drop(
    mut dropped: MessageReader<DroppedOnText>,
    mut focus: ResMut<TextFocus>,
    boxes: Query<Entity, With<SayBox>>,
) {
    if let Some(drop) = dropped.read().filter(|drop| boxes.contains(drop.on)).last() {
        focus.0 = Some(drop.on);
    }
}

pub(super) fn read_presses(
    mut events: MessageReader<UiEvent>,
    mut preferences: ResMut<Preferences>,
    mut chat: ResMut<Chat>,
    mut focus: ResMut<TextFocus>,
    boxes: Query<Entity, With<SayBox>>,
) {
    for event in events.read() {
        match (event.id.parts(), &event.value) {
            (("chat", "tabs"), UiValue::Choice { index, .. }) => chat.choose(*index),
            (("chat", "close_tab"), UiValue::Pressed) => {
                let chosen = chat.chosen;
                chat.close(chosen);
            }
            (("chat", "close"), UiValue::Pressed) => set_closed(&mut preferences, true),
            (("hud", "chat"), UiValue::Pressed) => {
                let closed = !preferences.chat.closed;
                set_closed(&mut preferences, closed);
            }
            _ => continue,
        }
        // A closed panel's box keeps no keyboard.
        if preferences.chat.closed && focus.0.is_some_and(|held| boxes.contains(held)) {
            focus.0 = None;
        }
    }
}
