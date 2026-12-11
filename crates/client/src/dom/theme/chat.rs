//! Bold writing (`strong`), and chat's own look: a black box with white
//! writing over the game's view (`panel.chat`, `div.chat`, `client: chat`).

use bevy::prelude::*;

use super::{Look, STACK, Theme};
use crate::dom::tag::Tag;

/// Chat's box: black, a little see-through so the game shows behind it.
pub const CHAT_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.85);

pub(super) fn add(theme: &mut Theme) {
    let bold = Look {
        bold: true,
        ..default()
    };
    theme.set(Tag::Strong, "", bold);
    let chat = Look {
        colour: Some(Color::WHITE),
        background: Some(CHAT_BACKGROUND),
        gap: STACK / 2.0,
        ..default()
    };
    theme.set(Tag::Div, "chat", chat);
    // The chat panel itself, moved by its grip and resized by its corners.
    theme.set(Tag::Panel, "chat", chat);
}
