//! Writing the panel's pages from what the server last told of the
//! companion (`CompanionSheet`) and what the player knows of it
//! (`OwnCompanions`: name, kind, morale).

use bevy::prelude::*;
use shared::companion::{CompanionSheet, Owned};
use shared::lang::Lang;
use shared::sheet::Attribute;

use super::state::SheetPanel;
use crate::common::Wording;
use crate::common::companions::OwnCompanions;
use crate::dom::Dom;

pub(super) fn show_pages(
    mut panel: ResMut<SheetPanel>,
    owned: Res<OwnCompanions>,
    wording: Res<Wording>,
    mut dom: Dom,
) {
    let Some(open) = &mut panel.0 else {
        return;
    };
    let one = owned.get(open.who);
    if !open.dirty && !owned.is_changed() {
        return;
    }
    open.dirty = false;
    if let Some(one) = one {
        let name = &one.companion.name;
        dom.set("companion_sheet/panel", "title", name);
        dom.set_text("companion_sheet/who", heading(one));
    }
    let Some(sheet) = &open.sheet else {
        dom.set_text("companion_sheet/what", "Asking the server...");
        return;
    };
    show_character(sheet, one, &mut dom);
    show_inventory(sheet, &mut dom);
    show_skills(sheet, &mut dom);
    show_spells(sheet, one, &wording.0, &mut dom);
}

/// Its name and what it is to the player.
fn heading(one: &Owned) -> String {
    let what = match one.companion.kind.is_hireling() {
        true => "hireling",
        false => "pet",
    };
    format!("{}, your {what}", one.companion.name)
}

fn show_character(sheet: &CompanionSheet, one: Option<&Owned>, dom: &mut Dom) {
    let def = sheet.creature.def();
    let what = format!("{}, {:?}, {:?}", def.name, sheet.gender, sheet.quality);
    dom.set_text("companion_sheet/what", what);
    let morale = one.filter(|one| one.companion.kind.is_hireling());
    let morale = morale.map(|one| format!("Morale {}", one.companion.morale.value()));
    dom.set_flag("companion_sheet/morale", "hidden", morale.is_none());
    dom.set_text("companion_sheet/morale", morale.unwrap_or_default());
    let vitals = sheet.vitals.map_or("Not here: resting".to_owned(), |v| {
        format!(
            "Health {} / {}, Mana {} / {}",
            v.health, v.most_health, v.mana, v.most_mana
        )
    });
    dom.set_text("companion_sheet/vitals", vitals);
    dom.empty("companion_sheet/attributes");
    let Some(attributes) = sheet.attributes else {
        return;
    };
    for (row, attribute) in Attribute::ALL.iter().enumerate() {
        dom.copy_template(
            "companion_sheet/attribute",
            "companion_sheet/attributes",
            row,
        );
        dom.set_text(
            &format!("companion_sheet/attribute_name.{row}"),
            attribute.name(),
        );
        let value = attributes.get(*attribute).to_string();
        dom.set_text(&format!("companion_sheet/attribute_value.{row}"), value);
    }
}

fn show_inventory(sheet: &CompanionSheet, dom: &mut Dom) {
    let carries = sheet.gear.is_some();
    dom.set_flag("companion_sheet/no_pack", "hidden", carries);
    dom.set_flag("companion_sheet/grids", "hidden", !carries);
    let read_only = carries && !sheet.editable;
    dom.set_flag("companion_sheet/read_only", "hidden", !read_only);
}

/// Every skill it knows, under its parent, with its value.
fn show_skills(sheet: &CompanionSheet, dom: &mut Dom) {
    dom.empty("companion_sheet/skills");
    let rows = sheet.skills.as_ref().map(crate::skills_page::known_rows);
    let rows = rows.unwrap_or_default();
    dom.set_flag("companion_sheet/no_skills", "hidden", !rows.is_empty());
    let Some(skills) = &sheet.skills else {
        return;
    };
    for (at, row) in rows.iter().enumerate() {
        dom.copy_template("companion_sheet/skill", "companion_sheet/skills", at);
        let name = format!("{}{}", "    ".repeat(row.depth), row.id.name());
        dom.set_text(&format!("companion_sheet/skill_name.{at}"), name);
        let value = skills.value(row.id);
        let value = format!("{}.{:02}", value / 100, value % 100);
        dom.set_text(&format!("companion_sheet/skill_value.{at}"), value);
    }
}

/// A hireling's spells, its favourites first.
fn show_spells(sheet: &CompanionSheet, one: Option<&Owned>, lang: &Lang, dom: &mut Dom) {
    let hireling = one.is_some_and(|one| one.companion.kind.is_hireling());
    dom.empty("companion_sheet/spells");
    let spells: Vec<String> = (sheet.spellbook.iter())
        .flat_map(|book| book.iter())
        .map(|kept| {
            let auto = || shared::spell::auto_name(&kept.spell, lang);
            kept.name.clone().unwrap_or_else(auto)
        })
        .collect();
    let empty_words = match hireling {
        true => "Their spellbook is empty.",
        false => "Pets don't cast spells.",
    };
    dom.set_text("companion_sheet/no_spells", empty_words);
    dom.set_flag("companion_sheet/no_spells", "hidden", !spells.is_empty());
    for (at, name) in spells.into_iter().enumerate() {
        dom.copy_template("companion_sheet/spell", "companion_sheet/spells", at);
        dom.set_text(&format!("companion_sheet/spell_name.{at}"), name);
    }
}
