//! Keeping each row's value and ring up to date as skills are practised, in
//! place, so the list isn't built again for every blow.

use bevy::prelude::*;

use super::circle::{RingOf, ring_value, tenths};
use super::markup::FORM;
use super::show::SkillsTab;
use crate::character::CharacterSheet;
use crate::dom::Dom;
use crate::widgets::SkillRing;

/// Sets each value and ring that differs from the skill's value now, while
/// the tab is filled.
pub(super) fn show_values(
    mut tab: ResMut<SkillsTab>,
    sheet: Res<CharacterSheet>,
    entities: Query<()>,
    mut rings: Query<(&RingOf, &mut SkillRing)>,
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
            let n = id.number();
            dom.set_text(&format!("{FORM}/value.{n}"), tenths(value));
        }
    }
    for (of, mut ring) in &mut rings {
        ring.set_if_neq(SkillRing::of(ring_value(skills, of.0), false));
    }
}
