//! Raising the on-screen keyboard on phones and tablets.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::{TextBox, TextFocus};
use crate::widgets::{ButtonPressed, soft_keyboard};

/// While a box that can be typed in has the keyboard, raises the on-screen
/// one, and puts it away after: on Android through its own text input
/// (`soft_keyboard::raise`), on iOS through winit (the window's IME), which
/// then types into the game as keys. The player may have put it away
/// themselves, which the game isn't told, so a tap on the same box raises it
/// again. Desktops have keys, and a browser raises it from a tap
/// (`place_soft_keyboard`), so there it only gives the keys back to the game
/// when no box wants them.
pub(in crate::widgets) fn raise_soft_keyboard(
    focus: Res<TextFocus>,
    boxes: Query<&TextBox>,
    mut pressed: MessageReader<ButtonPressed>,
    window: Option<Single<&mut Window, With<PrimaryWindow>>>,
    mut raised: Local<bool>,
) {
    let typed_in = (focus.0)
        .and_then(|entity| boxes.get(entity).ok())
        .is_some_and(|text_box| !text_box.read_only);
    soft_keyboard::keep_keys(typed_in);
    let tapped = pressed.read().filter(|press| focus.0 == Some(press.0));
    let tapped = tapped.count() > 0;
    let Some(up) = to_ask(*raised, cfg!(mobile) && typed_in, tapped) else {
        return;
    };
    // iOS only raises it again if it was put away first: away now, and up
    // next frame, when `raised` no longer agrees.
    let up = up && !(*raised && cfg!(target_os = "ios"));
    *raised = up;
    soft_keyboard::raise(up);
    if cfg!(target_os = "ios")
        && let Some(mut window) = window
    {
        window.ime_enabled = up;
    }
}

/// Whether to ask for the keyboard up (`true`) or away, or nothing. `tapped`:
/// the box that has the keyboard was tapped.
fn to_ask(raised: bool, wanted: bool, tapped: bool) -> Option<bool> {
    (raised != wanted || (wanted && tapped)).then_some(wanted)
}

#[cfg(test)]
mod tests;
