//! The panel shown or hidden (closed, or while connecting), and its tabs as
//! the chat holds them: Global, then each conversation by name, a dot before
//! one with lines not yet read; the button closing a conversation only on one.

use bevy::prelude::*;

use super::state::{Chat, TabKey};
use crate::common::{GameView, Preferences};
use crate::dom::Dom;

/// A tab's words.
pub(super) fn tab_words(key: &TabKey, unread: bool) -> String {
    let name = match key {
        TabKey::Global => "Global",
        TabKey::Group => "Group",
        TabKey::Tell(name) => name,
    };
    if unread {
        format!("\u{2022} {name}")
    } else {
        name.to_owned()
    }
}

pub(super) fn show_panel(
    preferences: Res<Preferences>,
    view: Res<State<GameView>>,
    mut dom: Dom,
    mut shown: Local<Option<bool>>,
) {
    let hidden = preferences.chat.closed || *view.get() == GameView::Connecting;
    if *shown != Some(hidden) {
        dom.set_flag("chat/panel", "hidden", hidden);
        *shown = Some(hidden);
    }
}

pub(super) fn show_tabs(mut chat: ResMut<Chat>, mut dom: Dom) {
    if !chat.tabs_changed {
        return;
    }
    let options = chat.tabs.iter().enumerate();
    let options = options.map(|(at, tab)| (at.to_string(), tab_words(&tab.key, tab.unread)));
    dom.set_options("chat/tabs", options.collect::<Vec<_>>());
    dom.set("chat/tabs", "value", &chat.chosen.to_string());
    dom.set_flag("chat/close_tab", "hidden", chat.chosen == 0);
    chat.tabs_changed = false;
}
