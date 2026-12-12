//! Tab completion on the chat box (`complete` has the rules). Tab, with the
//! caret at the end, shows the rest of a match in grey (the box's `suffix`),
//! the text and caret as they were; Tab again the next, Shift+Tab the one
//! before. Right arrow takes it; Space takes it with a space after; Enter
//! takes it and sends the line if it needs nothing more. Typing its next
//! character moves that across. Anything else drops it.
//!
//! The box has already done its own typing this frame (`DomInput::Presses`
//! runs first): a Space or a character is already in its text, which is how
//! they are seen here; Right arrow at the end moved nothing.

use bevy::prelude::*;

use super::complete::{Completion, Names, complete};
use super::state::Chat;
use crate::widgets::TextBox;

/// What the keys still do after the suggestion has had them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    /// As always: Enter sends what the box holds, Esc gives up the keyboard.
    Pass,
    /// Taken here: nothing else happens.
    Done,
}

/// Modifier keys, pressed alone, leave a suggestion showing.
fn modifier(key: &KeyCode) -> bool {
    matches!(
        key,
        KeyCode::ShiftLeft
            | KeyCode::ShiftRight
            | KeyCode::ControlLeft
            | KeyCode::ControlRight
            | KeyCode::AltLeft
            | KeyCode::AltRight
            | KeyCode::SuperLeft
            | KeyCode::SuperRight
    )
}

/// Shows a suggestion in the box, or puts it away.
fn show(text_box: &mut TextBox, chat: &mut Chat, completion: Option<Completion>) {
    let suffix = completion.as_ref().map(Completion::suggestion);
    let suffix = suffix.unwrap_or_default();
    if text_box.suffix != suffix {
        text_box.suffix = suffix;
    }
    chat.completion = completion;
}

/// Puts a suggestion away when the box loses the keyboard.
pub(super) fn drop_suggestion(text_box: &mut TextBox, chat: &mut Chat) {
    if chat.completion.is_some() {
        show(text_box, chat, None);
    }
}

/// The keys this frame, for the suggestion. `shift`: Shift is held (Tab goes
/// back). `at_end`: the caret is at the end with nothing selected. `names` gives the names to complete from.
pub(super) fn suggest<'a>(
    keys: &ButtonInput<KeyCode>,
    shift: bool,
    chat: &mut Chat,
    text_box: &mut TextBox,
    at_end: bool,
    names: impl FnOnce() -> Names<'a>,
) -> Outcome {
    let tab = keys.just_pressed(KeyCode::Tab);
    let Some(mut completion) = chat.completion.take() else {
        if tab
            && at_end
            && let Some(found) = complete(&text_box.text, names())
        {
            text_box.text = found.shown();
            show(text_box, chat, Some(found));
        }
        // Tab does nothing else in the box (never Next Target).
        return if tab { Outcome::Done } else { Outcome::Pass };
    };
    let shown = completion.shown();
    if text_box.text != shown {
        let added = text_box.text.strip_prefix(&shown).map(str::chars);
        let typed = added.and_then(|mut added| match (added.next(), added.next()) {
            (Some(typed), None) => Some(typed),
            _ => None,
        });
        match typed {
            Some(' ') if at_end && keys.just_pressed(KeyCode::Space) => {
                text_box.text = completion.taken(true);
                show(text_box, chat, None);
            }
            Some(typed) if at_end => match completion.type_through(typed) {
                Some(line) => {
                    let whole = line == completion.taken(false);
                    text_box.text = line;
                    let left = !whole && !completion.suggestion().is_empty();
                    show(text_box, chat, left.then_some(completion));
                }
                None => show(text_box, chat, None),
            },
            _ => show(text_box, chat, None),
        }
        return Outcome::Done;
    }
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    if !at_end {
        show(text_box, chat, None);
        Outcome::Pass
    } else if tab {
        completion.cycle(shift);
        show(text_box, chat, Some(completion));
        Outcome::Done
    } else if keys.just_pressed(KeyCode::ArrowRight) || enter {
        text_box.text = completion.taken(false);
        let sends = enter && completion.sends();
        show(text_box, chat, None);
        if sends { Outcome::Pass } else { Outcome::Done }
    } else if keys.get_just_pressed().any(|key| !modifier(key)) {
        show(text_box, chat, None);
        Outcome::Pass
    } else {
        chat.completion = Some(completion);
        Outcome::Pass
    }
}
