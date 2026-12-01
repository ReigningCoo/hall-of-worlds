//! Raising the on-screen keyboard on phones and tablets.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::{TextBox, TextFocus};
use crate::widgets::soft_keyboard;

/// While a box that can be typed in has the keyboard, raises the on-screen
/// one, and puts it away after: on Android through its own text input
/// (`soft_keyboard::raise`), on iOS through winit (the window's IME), which
/// then types into the game as keys. Desktops have keys, and a browser
/// raises it from a tap (`place_soft_keyboard`), so nothing happens there.
pub(in crate::widgets) fn raise_soft_keyboard(
    focus: Res<TextFocus>,
    boxes: Query<&TextBox>,
    window: Option<Single<&mut Window, With<PrimaryWindow>>>,
    mut raised: Local<bool>,
) {
    let typed_in = (focus.0)
        .and_then(|entity| boxes.get(entity).ok())
        .is_some_and(|text_box| !text_box.read_only);
    let wanted = cfg!(mobile) && typed_in;
    if wanted == *raised {
        return;
    }
    *raised = wanted;
    soft_keyboard::raise(wanted);
    if cfg!(target_os = "ios")
        && let Some(mut window) = window
    {
        window.ime_enabled = wanted;
    }
}
