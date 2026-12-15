//! While the requester shows, it has all input. Its darkening already stops
//! presses (the pointer is on it); this takes what a press on the interface
//! doesn't: the right button held (turning the camera), the wheel, fingers'
//! gestures and the keys. Enter presses its OK. Runs after the system menu
//! (`DomInput::Front`), which stays usable on top, Esc included.

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;

use super::Killed;
use crate::common::TouchGesture;

pub(in crate::vitals) fn take_input(
    mut killed: ResMut<Killed>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut scroll: ResMut<AccumulatedMouseScroll>,
    mut gesture: ResMut<TouchGesture>,
) {
    if !killed.is_open() {
        return;
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        killed.ok_by_key = true;
    }
    keys.reset_all();
    mouse.reset_all();
    *scroll = default();
    *gesture = default();
}
