//! Learn Skills' rows: every skill copied in as the panel is built, open as
//! the character left them, their values and circles as the server says, and
//! each row opened or closed remembered.

use bevy::prelude::*;

use super::learn_skills::{FORM, LearnList, LearnSkillsForm, OPEN_KEY};
use crate::common::{CurrentCharacter, Preferences};
use crate::dom::{Dom, UiEvent, UiValue};
use crate::skills_page::{
    SkillCircle, all_rows, fill_skill_row, open_skill_rows, remember_skill_row, show_skill_value,
};
use crate::widgets::UiId;
use shared::skill::SkillId;

/// Copies in a row for every skill once the list is built.
pub(super) fn fill_rows(
    new: Query<(), Added<LearnList>>,
    form: Res<LearnSkillsForm>,
    (current, preferences): (Res<CurrentCharacter>, Res<Preferences>),
    mut dom: Dom,
) {
    if new.is_empty() {
        return;
    }
    let open = open_skill_rows(&preferences, &current, OPEN_KEY);
    for row in all_rows() {
        let value = form
            .skills
            .as_ref()
            .and_then(|s| s.knows(row.id).then(|| s.value(row.id)));
        let open = open.iter().any(|path| path == row.id.path());
        fill_skill_row(&mut dom, FORM, &row, value, open);
    }
}

/// Each row's value and circle as the server last said, when it says.
pub(super) fn show_values(
    form: Res<LearnSkillsForm>,
    mut circles: Query<(&UiId, &mut SkillCircle)>,
    mut dom: Dom,
) {
    let value_of = |skill: SkillId| {
        let skills = form.skills.as_ref()?;
        skills.knows(skill).then(|| skills.value(skill))
    };
    for (id, mut circle) in &mut circles {
        if id.parts().0 != FORM || !(form.is_changed() || circle.is_added()) {
            continue;
        }
        let value = value_of(circle.skill);
        if form.is_changed() {
            show_skill_value(&mut dom, FORM, circle.skill, value);
        }
        let value = value.unwrap_or(0);
        if circle.value != value {
            circle.value = value;
        }
    }
}

/// Notes each row opened or closed, under the panel's own key.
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
            remember_skill_row(&mut preferences, &current, OPEN_KEY, skill, *open);
        }
    }
}
