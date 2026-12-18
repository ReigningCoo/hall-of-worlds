//! Write (crafting panels plan PR 6): the process on the bench written into
//! the Codex as a formula by kinds (`shared::alchemy::Formula`), under the
//! Name box's name or, left empty, the automatic one; any the rules accept,
//! whether or not it was ever made (owner, 2026-11-28), but only once every
//! box a loaded formula asks for is filled (what it names comes from the
//! stacks put in).

use bevy::prelude::*;
use shared::alchemy::{AlchemySkills, Form, Formula, Known, Planned, Product, Seen, preview};
use shared::herb::Herbs;
use shared::item::Inventory;
use shared::protocol::{ClientMessage, RecipeAsk};
use shared::recipe::{MOST_NAME_CHARS, fitting_name};

use super::bench::Bench;
use super::boxes::FORM;
use crate::character::CharacterSheet;
use crate::common::HerbTable;
use crate::connection::ToServer;
use crate::craft_panel::show_name_box;
use crate::dom::{Dom, UiEvent, UiValue};
use crate::inventory::Carried;

/// The Name box and what was last written: kept apart from the bench, so
/// typing doesn't draw the steps again.
#[derive(Resource, Default)]
pub(super) struct Writing {
    /// What is typed in the Name box (empty: the automatic name).
    pub(super) name: String,
    /// The formula last written, and its name.
    pub(super) written: Option<(Formula, String)>,
}

/// The formula the bench is now and what it makes, or why it can't be
/// written.
pub(super) fn writable(
    bench: &Bench,
    carried: &Inventory,
    herbs: &Herbs,
    skills: AlchemySkills,
) -> Result<(Formula, Planned), &'static str> {
    if bench.steps.is_empty() {
        return Err("Add a step to write");
    }
    if bench.missing_any(carried) {
        return Err("Something it asks for is still missing, shown in red");
    }
    let order = bench.order(1, None);
    let formula = Formula::of_order(&order, carried).ok_or("Something put in isn't carried")?;
    let planned = (formula.check(herbs, skills)).map_err(|_| "The rules refuse it as it is")?;
    Ok((formula, planned))
}

/// The name it is written under: the Name box's, else the automatic one.
pub(super) fn name_to_write(writing: &Writing, automatic: &str) -> Option<String> {
    fitting_name(&writing.name).or_else(|| fitting_name(automatic))
}

/// The automatic name: what it makes, after its strongest effect when the
/// character knows it ("Ointment of Strength", "Potion", "Pure alcohol").
pub(super) fn automatic_name(planned: &Planned, known: Known) -> String {
    let what = match &planned.product {
        Product::Nothing => return "Nothing worth keeping".to_owned(),
        Product::Alcohol { .. } => return "Pure alcohol".to_owned(),
        Product::Water { .. } => return "Water".to_owned(),
        Product::Dye { tint, .. } => return tint.name(),
        Product::Ink { .. } => return "Ink".to_owned(),
        Product::Potion { .. } => "Potion",
        Product::Mixture { form, .. } => match form {
            Form::Paste => "Paste",
            Form::Ointment => "Ointment",
            Form::Powder => "Powder",
            Form::Tincture => "Tincture",
        },
    };
    let doses = planned.product.contents().doses();
    let seen = preview(planned, known);
    let strongest = (doses.iter().zip(&seen)).max_by_key(|(dose, _)| dose.step.unsigned_abs());
    let name = match strongest {
        Some((dose, Seen::Known(_))) if dose.step < 0 => {
            format!("{what} against {}", dose.stat.name())
        }
        Some((dose, Seen::Known(_))) => format!("{what} of {}", dose.stat.name()),
        _ => what.to_owned(),
    };
    name.chars().take(MOST_NAME_CHARS).collect()
}

/// The Name box typed in, and Write pressed: the formula sent to be
/// written in (`RecipeAsk::Write`).
pub(super) fn answer_write(
    mut events: MessageReader<UiEvent>,
    bench: Res<Bench>,
    (carried, sheet, table): (Res<Carried>, Res<CharacterSheet>, Res<HerbTable>),
    mut writing: ResMut<Writing>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        match (event.id.parts(), &event.value) {
            ((FORM, "name_box"), UiValue::Text(text)) => writing.name.clone_from(text),
            ((FORM, "write"), UiValue::Pressed) => {
                let skills = AlchemySkills::of(&sheet.0.skills);
                let Ok((formula, planned)) = writable(&bench, &carried.0, &table.0, skills) else {
                    continue;
                };
                let known = Known {
                    herbs: &sheet.0.herbs,
                    fungi: &sheet.0.fungi,
                };
                let automatic = automatic_name(&planned, known);
                let Some(name) = name_to_write(&writing, &automatic) else {
                    continue;
                };
                let ask = RecipeAsk::Write {
                    formula: formula.clone(),
                    name: name.clone(),
                };
                to_server.write(ToServer(ClientMessage::Recipe(ask)));
                writing.written = Some((formula, name));
            }
            _ => {}
        }
    }
}

/// The Name box (its automatic name in grey), Write greyed while it can't
/// be written, and a word once the bench as it stands is written; whenever
/// the bench, what is carried, the skills or the box change. A new panel's
/// box is filled with what was typed before.
pub(super) fn show_write(
    bench: Res<Bench>,
    (carried, sheet, table): (Res<Carried>, Res<CharacterSheet>, Res<HerbTable>),
    writing: Res<Writing>,
    mut shown: Local<Option<Entity>>,
    mut dom: Dom,
) {
    let Some(document) = bench.document else {
        *shown = None;
        return;
    };
    let fresh = *shown != Some(document);
    let changed = bench.is_changed() || carried.is_changed() || sheet.is_changed();
    if !(fresh || changed || writing.is_changed() || table.is_changed()) {
        return;
    }
    *shown = Some(document);
    let skills = AlchemySkills::of(&sheet.0.skills);
    let can = writable(&bench, &carried.0, &table.0, skills);
    let known = Known {
        herbs: &sheet.0.herbs,
        fungi: &sheet.0.fungi,
    };
    let automatic = (can.as_ref().ok()).map_or(String::new(), |(_, p)| automatic_name(p, known));
    match fresh {
        true => show_name_box(&mut dom, FORM, &writing.name, &automatic),
        false => dom.set(&format!("{FORM}/name_box"), "placeholder", &automatic),
    }
    dom.set_flag(&format!("{FORM}/write"), "disabled", can.is_err());
    let note = match (&writing.written, &can) {
        (Some((written, name)), Ok((now, _))) if written == now => {
            format!("Written into your Codex as \u{201c}{name}\u{201d}.")
        }
        (_, Err(why)) if !bench.steps.is_empty() => format!("To write it: {why}."),
        _ => String::new(),
    };
    dom.set_text(&format!("{FORM}/written"), note);
}
