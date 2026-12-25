//! Android's side: GameActivity's own text input (GameTextInput) takes the
//! typing, as the browser's hidden input does. The game tells it what the box
//! says and reads back what the keyboard made of it; Return types a line
//! break there, which counts as Return.

use std::sync::Mutex;

use bevy::android::ANDROID_APP;
use bevy::android::android_activity::input::{
    ImeOptions, InputType, TextInputAction, TextInputState, TextSpan,
};

use super::asked::Asked;
use super::{Key, Rect, chars_before, utf16};

/// Keys pressed on the keyboard, which the game's own keys don't see.
static KEYS: Mutex<Vec<Key>> = Mutex::new(Vec::new());

/// What it was last told to hold: it does so on Java's own thread, a while
/// after.
static ASKED: Mutex<Asked> = Mutex::new(Asked::nothing());

/// The keyboard is raised by focus (`raise`), not by where boxes are.
pub fn set_boxes(_places: Vec<Rect>) {}

/// Raises the keyboard, or puts it away. Asked for as text of several lines,
/// so its Return types a line break rather than doing an action the game
/// never hears of; without suggestions, as the browser's input, and never
/// covering the whole screen in landscape.
pub fn raise(wanted: bool) {
    let Some(app) = ANDROID_APP.get() else {
        return;
    };
    if wanted {
        app.set_ime_editor_info(
            InputType::TYPE_CLASS_TEXT
                | InputType::TYPE_TEXT_FLAG_MULTI_LINE
                | InputType::TYPE_TEXT_FLAG_NO_SUGGESTIONS,
            TextInputAction::None,
            ImeOptions::IME_FLAG_NO_FULLSCREEN,
        );
        app.show_soft_input(false);
    } else {
        app.hide_soft_input(false);
    }
}

/// The game's own keys always reach it.
pub fn keep_keys(_wanted: bool) {}

/// What the box says, with its selection from `anchor` to `caret` (in
/// characters). Left alone when the keyboard already has it, as setting it
/// again would interrupt a word being typed.
pub fn show_text(text: &str, anchor: usize, caret: usize) {
    let Some(app) = ANDROID_APP.get() else {
        return;
    };
    let (start, end) = (utf16(text, anchor) as usize, utf16(text, caret) as usize);
    let now = app.text_input_state();
    let mut asked = ASKED.lock().expect("never poisoned");
    let same = now.text == text && (now.selection.start, now.selection.end) == (start, end);
    if same && !asked.waiting() {
        return;
    }
    asked.ask(text, &now.text);
    app.set_text_input_state(TextInputState {
        text: text.to_owned(),
        selection: TextSpan { start, end },
        compose_region: None,
    });
}

/// What has been typed there, if it differs from `current`, and where the
/// caret is now, in characters (Java counts in UTF-16 units). A new line break
/// is Return. Nothing while it hasn't yet taken what the box says.
pub fn typed(current: &str) -> Option<(String, usize)> {
    let state = ANDROID_APP.get()?.text_input_state();
    let done = ASKED.lock().expect("never poisoned").done(&state.text);
    if !done || state.text == current {
        return None;
    }
    if state.text.matches('\n').count() > current.matches('\n').count() {
        KEYS.lock().expect("never poisoned").push(Key::Return);
    }
    let caret = chars_before(&state.text, state.selection.end);
    Some((state.text, caret))
}

pub fn take_keys() -> Vec<Key> {
    std::mem::take(&mut *KEYS.lock().expect("never poisoned"))
}
