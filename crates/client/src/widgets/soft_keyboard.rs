//! Typing into text boxes on a device with no keyboard. A canvas can't raise the
//! on-screen keyboard, so in the browser a hidden HTML `textarea` takes the
//! typing (a `textarea`, so a box of several lines gets its line breaks; a box
//! of one line drops them, and Return there gives up the keyboard).
//! Browsers only let it take focus during the tap itself, not a frame later, so
//! a listener on the canvas does that, using the boxes' places sent each frame
//! (`browser.rs`).
//! On Android, GameActivity's own text input works the same way, raised and
//! put away as a box gains and loses the keyboard (`raise`; `android.rs`).
//! On iOS winit raises it (the window's IME) and types into the game as keys
//! (`text_box::raise_soft_keyboard`), so nothing here is needed.
//! Desktops have real keys, and all of this does nothing.

use bevy::math::Rect;

/// A key pressed in the hidden input, which the game's own keys don't see.
#[cfg_attr(
    not(any(target_arch = "wasm32", target_os = "android")),
    allow(dead_code)
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Return,
    Escape,
}

/// Where a place in characters is in UTF-16 units, as browsers and Java count.
#[cfg_attr(
    not(any(target_arch = "wasm32", target_os = "android")),
    allow(dead_code)
)]
fn utf16(text: &str, place: usize) -> u32 {
    text.chars().take(place).map(char::len_utf16).sum::<usize>() as u32
}

/// How many characters come before this place in UTF-16 units.
#[cfg_attr(
    not(any(target_arch = "wasm32", target_os = "android")),
    allow(dead_code)
)]
fn chars_before(text: &str, units: usize) -> usize {
    let mut counted = 0;
    text.chars()
        .take_while(|c| {
            counted += c.len_utf16();
            counted <= units
        })
        .count()
}

mod asked;
mod give_back;

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod platform {
    use super::{Key, Rect};

    pub fn set_boxes(_places: Vec<Rect>) {}
    pub fn raise(_wanted: bool) {}
    pub fn keep_keys(_wanted: bool) {}
    pub fn show_text(_text: &str, _anchor: usize, _caret: usize) {}
    pub fn typed(_current: &str) -> Option<(String, usize)> {
        None
    }
    pub fn take_keys() -> Vec<Key> {
        Vec::new()
    }
}

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
use browser as platform;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
use android as platform;

pub(super) use platform::{keep_keys, raise, set_boxes, show_text, take_keys, typed};

#[cfg(test)]
mod tests;
