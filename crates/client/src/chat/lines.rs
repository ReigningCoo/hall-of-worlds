//! The chosen tab's lines in the log's canvas, one `StyledText` a line: only
//! new lines are added, and the oldest go past what a tab keeps; everything is
//! written again when another tab is chosen, the time's settings change or the
//! player's name comes.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::markup::LinesCanvas;
use super::names::{LineName, click_name};
use super::state::{Chat, LINES_KEPT, Line, TabKey};
use super::words::{name_at, runs};
use crate::common::{ChatPrefs, Preferences};
use crate::dom::Solid;
use crate::widgets::{TextSize, styled_text};

/// What the canvas shows now.
#[derive(Default)]
pub(super) struct Shown {
    tab: Option<TabKey>,
    added: u64,
    prefs: Option<ChatPrefs>,
    own: Option<String>,
    lines: VecDeque<Entity>,
}

pub(super) fn show_lines(
    mut commands: Commands,
    chat: Res<Chat>,
    preferences: Res<Preferences>,
    canvas: Option<Single<Entity, With<LinesCanvas>>>,
    mut shown: Local<Shown>,
) {
    let Some(canvas) = canvas else {
        return;
    };
    let tab = &chat.tabs[chat.chosen];
    let prefs = preferences.chat;
    let again = shown.tab.as_ref() != Some(&tab.key)
        || shown.prefs != Some(prefs)
        || shown.own != chat.own_name;
    if again {
        for line in shown.lines.drain(..) {
            commands.entity(line).despawn();
        }
        shown.tab = Some(tab.key.clone());
        shown.prefs = Some(prefs);
        shown.own.clone_from(&chat.own_name);
        shown.added = tab.added - tab.lines.len() as u64;
    }
    let new = (tab.added - shown.added).min(tab.lines.len() as u64) as usize;
    if new == 0 {
        return;
    }
    shown.added = tab.added;
    let own = chat.own_name.as_deref();
    for line in tab.lines.iter().skip(tab.lines.len() - new) {
        let entity = spawn_line(&mut commands, *canvas, line, own, prefs);
        shown.lines.push_back(entity);
    }
    while shown.lines.len() > LINES_KEPT {
        if let Some(old) = shown.lines.pop_front() {
            commands.entity(old).despawn();
        }
    }
}

/// One line, its name clickable unless it is the player's own.
fn spawn_line(
    commands: &mut Commands,
    canvas: Entity,
    line: &Line,
    own: Option<&str>,
    prefs: ChatPrefs,
) -> Entity {
    let node = Node {
        width: Val::Percent(100.0),
        ..default()
    };
    let text = styled_text(runs(line, own, prefs), TextSize::Medium);
    let mut spawned = commands.spawn((text, node, Solid, ChildOf(canvas)));
    let others = own.is_none_or(|own| shared::name::key(own) != shared::name::key(&line.name));
    if let Some(run) = name_at(line, prefs).filter(|_| others) {
        let name = line.name.clone();
        spawned.insert(LineName { name, run }).observe(click_name);
    }
    spawned.id()
}
