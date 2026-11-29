//! Small pieces the canvases are drawn from: a word or two, and widget ids.

use bevy::prelude::*;

use crate::widgets::{INK, TextSize, UiId};

/// A widget id for the debug API: `spell_design/<name>.<at>`.
pub(super) fn id(name: &'static str, at: usize) -> UiId {
    UiId::new("spell_design", name).at(at)
}

/// A word or two in ink.
pub(super) fn spawn_words(parent: &mut ChildSpawnerCommands, words: &str, width: Option<f32>) {
    let node = Node {
        width: width.map_or(Val::Auto, px),
        align_self: AlignSelf::Center,
        ..default()
    };
    parent.spawn((
        node,
        Text::new(words),
        TextSize::Medium.font(),
        TextColor(INK),
    ));
}
