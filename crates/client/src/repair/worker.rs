//! The Worker dropdown on the Repair panel (companions' home plan PR 11):
//! filled from the hirelings owned when the panel opens or they change;
//! with a hireling chosen, Its own things shows and Repair is offered for
//! any item chosen, as the server may find it more to work with than the
//! panel knows of (what is in the player's chest at the inn, the bench it
//! faces), with You only for one that can be mended now.

use bevy::prelude::*;

use super::details::Details;
use super::panel::RepairPanel;
use super::show::ToolsCanvas;
use crate::common::companions::{CompanionSheets, OwnCompanions};
use crate::craft_panel::Workers;
use crate::dom::Dom;

pub(super) fn show_workers(
    panel: Res<RepairPanel>,
    (owned, mut workers): (Res<OwnCompanions>, ResMut<Workers>),
    added: Query<(), Added<ToolsCanvas>>,
    mut sheets: ResMut<CompanionSheets>,
    mut dom: Dom,
) {
    // Its gear and skills are told while the panel may show them.
    let looking = workers.of("repair").filter(|_| panel.document.is_some());
    sheets.want("repair", looking);
    if panel.document.is_none() {
        return;
    }
    if owned.is_changed() || !added.is_empty() {
        workers.show(&mut dom, "repair", &owned);
    }
    if !(panel.is_changed() || workers.is_changed() || !added.is_empty()) {
        return;
    }
    let hireling = workers.of("repair").is_some();
    dom.set_flag("repair/own", "hidden", !hireling);
    if let Some(details) = &panel.details {
        dom.set_flag("repair/go", "disabled", !offered(details, hireling));
    }
}

/// Whether Repair is offered: to a hireling always, else when the player
/// can do it now and isn't already at a repair.
pub(super) fn offered(details: &Details, hireling: bool) -> bool {
    hireling || (details.refused.is_none() && !details.waiting)
}
