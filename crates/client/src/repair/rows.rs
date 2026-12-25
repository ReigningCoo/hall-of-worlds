//! The list: every item that can be repaired or cleaned
//! (`durability::repairable`) on the tab chosen, a row each with its
//! picture, its name as a button choosing it (pressed in while chosen) and
//! its condition and ceiling. Drawn again only when what the rows show
//! changes; choosing only moves the pressed-in look.

use bevy::prelude::*;
use shared::durability::{Condition, FULL, RepairAt, Repairable, repairable};
use shared::id::Id;
use shared::item::Item;

use super::here::Near;
use super::markup::NOTHING_NEAR;
use super::panel::{RepairPanel, Tab};
use crate::dom::Dom;
use crate::inventory::Carried;

/// What one row shows.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) id: Id,
    pub(super) item: Item,
    pub(super) name: String,
    pub(super) condition: Condition,
}

/// Whether `found` belongs on `tab`.
pub(super) fn on_tab(tab: Tab, found: &Repairable) -> bool {
    match tab {
        Tab::Everything => true,
        Tab::Wearing => found.at == RepairAt::Carried && found.worn,
        Tab::Carrying => found.at == RepairAt::Carried && !found.worn,
        Tab::Nearby => found.at != RepairAt::Carried,
    }
}

/// A percentage in hundredths, as "87.4%".
pub(super) fn percent(hundredths: u16) -> String {
    let tenths = hundredths / 10;
    match tenths % 10 {
        0 => format!("{}%", tenths / 10),
        rest => format!("{}.{rest}%", tenths / 10),
    }
}

/// A row's condition: "Broken", "40%", or "40% (repairs to 90%)" when
/// decay has lowered its ceiling, as the item popup says it.
pub(super) fn condition_words(condition: Condition) -> String {
    let now = match condition.is_broken() {
        true => "Broken".to_owned(),
        false => percent(condition.now),
    };
    match condition.ceiling < FULL {
        true => format!("{now} (repairs to {})", percent(condition.ceiling)),
        false => now,
    }
}

/// Keeps the rows to what can be repaired on the tab chosen.
pub(super) fn show_rows(
    mut panel: ResMut<RepairPanel>,
    carried: Res<Carried>,
    near: Near,
    mut dom: Dom,
) {
    if panel.document.is_none() {
        return;
    }
    if !(panel.is_changed() || carried.is_changed() || near.is_changed()) {
        return;
    }
    let near = near.now();
    let tab = panel.tab;
    let rows: Vec<Row> = (repairable(&carried.0, &near.place()).iter())
        .filter(|found| on_tab(tab, found))
        .map(|found| Row {
            id: found.item.id,
            item: found.item.clone(),
            name: found.item.name(),
            condition: found.item.condition,
        })
        .collect();
    if rows == panel.rows && !panel.redraw {
        if panel.marked != panel.chosen {
            for (at, row) in rows.iter().enumerate() {
                let chosen = panel.chosen == Some(row.id);
                dom.set_flag(&format!("repair/choose.{at}"), "selected", chosen);
            }
            panel.marked = panel.chosen;
        }
        return;
    }
    panel.redraw = false;
    let empty = match tab {
        Tab::Nearby => NOTHING_NEAR,
        _ => "Nothing here needs repairing.",
    };
    dom.set_text("repair/empty", empty);
    dom.set_flag("repair/empty", "hidden", !rows.is_empty());
    dom.set_flag("repair/scroll", "hidden", rows.is_empty());
    dom.empty("repair/items");
    for (at, row) in rows.iter().enumerate() {
        dom.copy_template("repair/row", "repair/items", at);
        let id = |name: &str| format!("repair/{name}.{at}");
        dom.set_text(&id("choose"), row.name.clone());
        dom.set_flag(&id("choose"), "selected", panel.chosen == Some(row.id));
        dom.set_text(&id("condition"), condition_words(row.condition));
    }
    if panel
        .chosen
        .is_some_and(|chosen| !rows.iter().any(|row| row.id == chosen))
    {
        panel.chosen = None;
    }
    panel.marked = panel.chosen;
    panel.rows = rows;
}
