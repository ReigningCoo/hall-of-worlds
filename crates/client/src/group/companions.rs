//! The Group panel's section of the player's own companions (companions
//! plan PR 4): a row each with its stance as a dropdown, as the Companions
//! panel has them; a stance chosen is asked of the server, and the
//! Companions button opens that panel.

use bevy::prelude::*;
use shared::companion::CompanionAsk;
use shared::id::Id;

use super::state::GroupPanel;
use crate::common::companions::{OwnCompanions, stance_of, stance_options, stance_value};
use crate::dom::{Dom, UiValue};

/// What the section asks for: a stance for a row's companion, or the
/// Companions panel (`Err`).
pub(super) fn ask_of(
    rows: &[Id],
    owned: &OwnCompanions,
    name: &str,
    index: Option<usize>,
    value: &UiValue,
) -> Option<Result<CompanionAsk, ()>> {
    match (name, value) {
        ("companions", UiValue::Pressed) => Some(Err(())),
        ("companion_stance", UiValue::Choice { value, .. }) => {
            let who = *rows.get(index?)?;
            let stance = stance_of(value)?;
            let now = owned.get(who).map(|one| one.companion.stance);
            (now != Some(stance)).then_some(Ok(CompanionAsk::Stance { who, stance }))
        }
        _ => None,
    }
}

/// Draws the section again when the companions change or the panel opens.
pub(super) fn show_companions(
    owned: Res<OwnCompanions>,
    mut panel: ResMut<GroupPanel>,
    mut dom: Dom,
    mut drawn: Local<Option<Entity>>,
) {
    if !panel.is_open() || (*drawn == panel.document && !owned.is_changed()) {
        return;
    }
    *drawn = panel.document;
    dom.set_flag("group/no_companions", "hidden", !owned.owned.is_empty());
    dom.empty("group/companion_list");
    panel.companion_rows.clear();
    for (at, one) in owned.owned.iter().enumerate() {
        dom.copy_template("group/companion", "group/companion_list", at);
        dom.set_text(&format!("group/companion_name.{at}"), &one.companion.name);
        let stance = format!("group/companion_stance.{at}");
        dom.set_options(&stance, stance_options());
        dom.set(&stance, "value", &stance_value(one.companion.stance));
        panel.companion_rows.push(one.companion.id);
    }
}
