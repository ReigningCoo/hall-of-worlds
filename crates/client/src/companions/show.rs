//! The open Companions panel drawn from `OwnCompanions`: a row per
//! companion (its name, what it is and whether it is with the player or kept
//! at The Way Inn, its stance chosen in a dropdown, a hireling's script and
//! toggles (`script.rs`) and its morale and pay (`pay_words`), a
//! pet's trick and a trick to train in,
//! Leave here or Call, only at the inn, and Dismiss).

use bevy::prelude::*;
use shared::companion::{CompanionKind, Owned};
use shared::protocol::LevelKind;

use super::state::CompanionsPanel;
use crate::common::CurrentDungeon;
use crate::common::companions::{OwnCompanions, stance_options, stance_value};
use crate::dom::Dom;

/// What a row says it is: "Pet", "Hireling" or "Escorted", and where if not
/// following the player: kept at the inn, or waiting in their room there.
pub(super) fn what(one: &Owned) -> String {
    let kind = match one.companion.kind {
        CompanionKind::Pet => "Pet",
        CompanionKind::Hireling => "Hireling",
        CompanionKind::Escort => "Escorted",
    };
    match (one.with_you, one.waiting) {
        (true, false) => kind.to_owned(),
        (true, true) => format!("{kind}, waiting in your room"),
        (false, _) => format!("{kind}, at the inn"),
    }
}

/// A hireling's morale and pay as the row shows it (PR 11): "Morale 60,
/// 40 copper a day + 10%" (with the share owed); nothing for the rest.
pub(super) fn pay_words(one: &Owned) -> String {
    let companion = &one.companion;
    if !companion.is_paid() {
        return String::new();
    }
    let morale = companion.morale.value();
    let wage = match one.with_you {
        true => companion.pay.wage,
        false => companion.pay.retainer(),
    };
    let mut words = format!("Morale {morale}, {wage} copper a day");
    if companion.pay.share > 0 {
        words += &format!(" + {}%", companion.pay.share);
    }
    if companion.owed_share > 0 {
        words += &format!(" ({} owed)", companion.owed_share);
    }
    words
}

/// Whether a row's Leave here or Call may be pressed: only at The Way Inn,
/// and never to leave an escortee there.
pub(super) fn may_place(one: &Owned, at_inn: bool) -> bool {
    at_inn && !(one.with_you && one.companion.kind == CompanionKind::Escort)
}

/// Draws the panel again when the companions change, or the player goes
/// into or out of the inn.
pub(super) fn show_panel(
    owned: Res<OwnCompanions>,
    dungeon: Res<CurrentDungeon>,
    mut panel: ResMut<CompanionsPanel>,
    mut was_at_inn: Local<bool>,
    mut dom: Dom,
) {
    let at_inn = (dungeon.info.as_ref()).is_some_and(|info| info.kind == LevelKind::Inn);
    let moved = std::mem::replace(&mut *was_at_inn, at_inn) != at_inn;
    if !panel.is_open() || !(panel.dirty || owned.is_changed() || moved) {
        return;
    }
    panel.dirty = false;
    dom.set_flag("companions/none", "hidden", !owned.owned.is_empty());
    dom.empty("companions/list");
    panel.rows.clear();
    for (at, one) in owned.owned.iter().enumerate() {
        dom.copy_template("companions/row", "companions/list", at);
        dom.set_text(&format!("companions/name.{at}"), &one.companion.name);
        dom.set_text(&format!("companions/what.{at}"), what(one));
        let stance = format!("companions/stance.{at}");
        dom.set_options(&stance, stance_options());
        dom.set(&stance, "value", &stance_value(one.companion.stance));
        show_script(&mut dom, at, one);
        let pay = pay_words(one);
        dom.set_flag(&format!("companions/pay.{at}"), "hidden", pay.is_empty());
        dom.set_text(&format!("companions/pay.{at}"), pay);
        show_tricks(&mut dom, at, one);
        let allowed = may_place(one, at_inn);
        for (button, shown) in [("leave", one.with_you), ("call", !one.with_you)] {
            let id = format!("companions/{button}.{at}");
            dom.set_flag(&id, "hidden", !shown);
            dom.set_flag(&id, "disabled", !allowed);
        }
        panel.rows.push(one.companion.id);
    }
}

/// A hireling's script dropdown (greyed where it lacks something) and its
/// toggles; hidden for others (PR 12).
fn show_script(dom: &mut Dom, at: usize, one: &Owned) {
    let hireling = one.companion.kind == CompanionKind::Hireling;
    let script = format!("companions/script.{at}");
    dom.set_flag(&script, "hidden", !hireling);
    dom.set_flag(&format!("companions/toggles.{at}"), "hidden", !hireling);
    for (name, _) in super::script::TOGGLES {
        let id = format!("companions/{name}.{at}");
        dom.set_flag(&id, "hidden", !hireling);
        let on = super::script::toggle_on(one.companion.toggles, name);
        dom.set_flag(&id, "checked", on.unwrap_or(false));
    }
    if !hireling {
        return;
    }
    let (options, greyed) = super::script::script_options(one);
    dom.set_options(&script, options);
    dom.set_options_greyed(&script, greyed);
    dom.set(
        &script,
        "value",
        &super::script::script_value(one.companion.script),
    );
}

/// A pet's trick and Train dropdowns; hidden for others.
fn show_tricks(dom: &mut Dom, at: usize, one: &Owned) {
    let pet = one.companion.kind == CompanionKind::Pet;
    let (trick, train) = (
        format!("companions/trick.{at}"),
        format!("companions/train.{at}"),
    );
    dom.set_flag(&trick, "hidden", !pet);
    dom.set_flag(&train, "hidden", !pet);
    if !pet {
        return;
    }
    dom.set_options(&trick, super::tricks::trick_options(one));
    dom.set(
        &trick,
        "value",
        &super::tricks::trick_value(one.companion.trick),
    );
    let options = super::tricks::train_options(one);
    dom.set_flag(&train, "disabled", options.len() < 2);
    dom.set_options(&train, options);
    dom.set(&train, "value", "train");
}
