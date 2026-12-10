//! The open rows, remembered per character and server in `Preferences`
//! (`open_skills`), so the tab opens again as it was left: saved as each row
//! opens or closes, read when the list is built. Kept as skill paths, as
//! skill numbers are never saved.

use bevy::prelude::*;
use shared::skill::SkillId;

use super::markup::FORM;
use crate::common::{CurrentCharacter, Preferences};
use crate::dom::{UiEvent, UiValue};

/// The paths of the rows left open by the character being played.
pub(super) fn open_paths(preferences: &Preferences, current: &CurrentCharacter) -> Vec<String> {
    let Some(id) = current.id else {
        return Vec::new();
    };
    (preferences.open_skills.get(&current.server))
        .and_then(|characters| characters.get(&id))
        .cloned()
        .unwrap_or_default()
}

/// Notes each row opened or closed.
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
        let (Some(skill), Some(character)) = (number.and_then(SkillId::from_number), current.id)
        else {
            continue;
        };
        let mut paths = open_paths(&preferences, &current);
        if !set_open(&mut paths, skill.path(), *open) {
            continue;
        }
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
