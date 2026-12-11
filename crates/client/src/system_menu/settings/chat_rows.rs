//! Settings' Gameplay page's chat rows: "Show Time in Chat" (on by default)
//! and "24-Hour Clock" (off), how the chat panel writes when each line came
//! (`common::ChatPrefs`).

use bevy::prelude::*;

use crate::common::{ChatPrefs, Preferences};
use crate::dom::{Dom, UiEvent, UiValue};

const TIME: &str = "settings.gameplay/chat_time";
const CLOCK: &str = "settings.gameplay/chat_24h";

/// Shows the switches as the preferences hold them.
pub(in crate::system_menu) fn show_chat_rows(
    preferences: Res<Preferences>,
    mut dom: Dom,
    mut shown: Local<Option<ChatPrefs>>,
) {
    let now = preferences.chat;
    if *shown == Some(now) {
        return;
    }
    dom.set_flag(TIME, "checked", now.show_time);
    dom.set_flag(CLOCK, "checked", now.clock_24);
    dom.set(
        "settings.gameplay/chat_time_row",
        "title",
        "Writes the time each line came before it in chat, by this computer's clock.",
    );
    dom.set(
        "settings.gameplay/chat_24h_row",
        "title",
        "Writes chat's times as 21:07 instead of 9:07pm.",
    );
    *shown = Some(now);
}

pub(in crate::system_menu) fn use_chat_rows(
    mut events: MessageReader<UiEvent>,
    mut preferences: ResMut<Preferences>,
) {
    for event in events.read() {
        let UiValue::Flag(on) = event.value else {
            continue;
        };
        match event.id.parts() {
            ("settings.gameplay", "chat_time") => preferences.chat.show_time = on,
            ("settings.gameplay", "chat_24h") => preferences.chat.clock_24 = on,
            _ => {}
        }
    }
}
