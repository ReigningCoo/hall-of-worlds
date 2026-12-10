//! The open rows, remembered per character and server in `Preferences`
//! (`open_skills`), so the tab opens again as it was left: saved as each row
//! opens or closes, read when the list is built. Kept as skill paths, as
//! skill numbers are never saved.

use bevy::prelude::*;
use shared::skill::SkillId;

use super::markup::FORM;
use crate::common::{CurrentCharacter, Preferences};
use crate::dom::{UiEvent, UiValue};

/// Every path kept for the character being played, whatever list's.
pub(super) fn open_paths(preferences: &Preferences, current: &CurrentCharacter) -> Vec<String> {
    let Some(id) = current.id else {
        return Vec::new();
    };
    (preferences.open_skills.get(&current.server))
        .and_then(|characters| characters.get(&id))
        .cloned()
        .unwrap_or_default()
}

/// Notes each of the tab's rows opened or closed.
pub(super) fn remember_open(
    mut events: MessageReader<UiEvent>,
    current: Res<CurrentCharacter>,
    mut preferences: ResMut<Preferences>,
) {
    for UiEvent { id, value } in events.read() {
        let (UiValue::Flag(open), (FORM, "row")) = (value, id.parts()) else {
            continue;
        };
        let number = id.index().and_then(|at| u16::try_from(at).ok());
        if let Some(skill) = number.and_then(SkillId::from_number) {
            remember_skill_row(&mut preferences, &current, "", skill, *open);
        }
    }
}

/// The paths of the rows a list left open for the character being played:
/// the Skills tab's under the key `""`, another list's under its own (kept as
/// `<key>:<path>` beside the tab's, as no skill path holds a colon).
pub fn open_skill_rows(
    preferences: &Preferences,
    current: &CurrentCharacter,
    key: &str,
) -> Vec<String> {
    let kept = open_paths(preferences, current).into_iter();
    match key {
        "" => kept.filter(|path| !path.contains(':')).collect(),
        _ => kept
            .filter_map(|path| Some(path.strip_prefix(key)?.strip_prefix(':')?.to_owned()))
            .collect(),
    }
}

/// Notes a row of the list kept under `key` opened or closed, for the
/// character being played (nothing with none).
pub fn remember_skill_row(
    preferences: &mut Preferences,
    current: &CurrentCharacter,
    key: &str,
    skill: SkillId,
    open: bool,
) {
    let Some(character) = current.id else {
        return;
    };
    let path = match key {
        "" => skill.path().to_owned(),
        _ => format!("{key}:{}", skill.path()),
    };
    let mut paths = open_paths(preferences, current);
    if set_open(&mut paths, &path, open) {
        let characters = preferences.open_skills.entry(current.server.clone());
        characters.or_default().insert(character, paths);
    }
}

/// Opens or closes `path` among the open ones, saying whether that changed
/// them.
pub(super) fn set_open(paths: &mut Vec<String>, path: &str, open: bool) -> bool {
    let at = paths.iter().position(|it| it == path);
    match (at, open) {
        (None, true) => paths.push(path.to_owned()),
        (Some(at), false) => {
            paths.remove(at);
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests;
