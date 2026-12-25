//! The Astrolabe's panel, of its own marble in place of parchment
//! (`panel.stone`; its veins are drawn by `astrolabe`).

use bevy::prelude::*;

use super::{Look, STACK, Theme};
use crate::dom::tag::Tag;

/// The gates' stone (`hall_view`'s `gate.rs`).
const STONE: Color = Color::srgb(0.84, 0.816, 0.776);

pub(super) fn add(theme: &mut Theme) {
    let stone = Look {
        background: Some(STONE),
        gap: STACK,
        ..default()
    };
    theme.set(Tag::Panel, "stone", stone);
}
