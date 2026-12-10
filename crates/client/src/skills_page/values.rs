//! Keeping each row's value and circle up to date as skills are practised, in
//! place, so the list isn't built again for every blow.

use bevy::prelude::*;

use super::circle::{SkillCircle, SkillIcon};
use super::markup::FORM;
use super::row::show_skill_value;
use super::show::SkillsTab;
use crate::character::CharacterSheet;
use crate::dom::Dom;

/// Sets each value and circle that differs from the skill's value now, while
/// the tab is filled.
pub(super) fn show_values(
    mut tab: ResMut<SkillsTab>,
    sheet: Res<CharacterSheet>,
    entities: Query<()>,
    mut circles: Query<&mut SkillCircle, With<SkillIcon>>,
    mut dom: Dom,
) {
    if !tab.is_filled(&entities) || !sheet.is_changed() {
        return;
    }
    let skills = &sheet.0.skills;
    for (id, shown) in &mut tab.values {
        let value = skills.value(*id);
        if *shown != value {
            *shown = value;
            show_skill_value(&mut dom, FORM, *id, Some(value));
        }
    }
    for mut circle in &mut circles {
        let value = skills.value(circle.skill);
        if circle.value != value {
            circle.value = value;
        }
    }
}
