//! Opening and closing the panel: the Repair ability opens it (on the tab
//! last chosen) or closes it; Repair in the menu of choices on an item opens
//! it on Everything with that item chosen; its close button and leaving the
//! game close it.

use bevy::prelude::*;
use shared::ability::Ability;

use super::OpenRepair;
use super::markup::REPAIR;
use super::panel::{RepairPanel, Tab};
use super::show::ToolsCanvas;
use crate::common::{OpenPanels, Session};
use crate::dom::{Dom, SlotShown, UiEvent, UiValue, document, top_strip};
use crate::widgets::UiId;

/// The tabs' words, in order.
pub(super) const TAB_NAMES: [&str; 4] = ["Everything", "Wearing", "Carrying", "Nearby"];

pub(super) fn open_panel(
    mut asked: MessageReader<OpenRepair>,
    mut panel: ResMut<RepairPanel>,
    mut dom: Dom,
    mut commands: Commands,
) {
    let Some(&OpenRepair { item }) = asked.read().last() else {
        return;
    };
    if let Some(item) = item {
        // On the item: Everything, with it chosen.
        panel.tab = Tab::Everything;
        panel.chosen = Some(item);
        panel.redraw = true;
    }
    match panel.document {
        Some(_) if item.is_some() => {}
        Some(document) => {
            commands.entity(document).despawn();
            panel.closed();
            return;
        }
        None => {
            let document = commands.spawn(document(&REPAIR)).insert(top_strip()).id();
            panel.document = Some(document);
            panel.redraw = true;
        }
    }
    let at = Tab::ALL
        .iter()
        .position(|&tab| tab == panel.tab)
        .unwrap_or(0);
    dom.set("repair/tabs", "value", TAB_NAMES[at]);
}

/// Marks the built tools canvas and the rows' slots.
pub(super) fn bind_panel(mut commands: Commands, new: Query<(Entity, &UiId), Added<UiId>>) {
    for (entity, id) in &new {
        match id.parts() {
            ("repair", "tools") => {
                commands.entity(entity).insert(ToolsCanvas);
            }
            ("repair", "picture") => {
                commands.entity(entity).insert(SlotShown::default());
            }
            _ => {}
        }
    }
}

/// Forgets the panel once its close button has closed it, and closes it on
/// leaving the game.
pub(super) fn notice_closed(
    mut events: MessageReader<UiEvent>,
    mut panel: ResMut<RepairPanel>,
    session: Res<Session>,
    mut commands: Commands,
) {
    let closed = (events.read())
        .any(|event| event.id == UiId::new("repair", "panel") && event.value == UiValue::Closed);
    let Some(document) = panel.document else {
        return;
    };
    if closed || !session.is_playing() {
        commands.entity(document).despawn();
        panel.closed();
    }
}

/// Says whether the panel is open, for the ability's look on the action bar
/// and the Abilities page.
pub(super) fn tell_open(panel: Res<RepairPanel>, mut panels: ResMut<OpenPanels>) {
    OpenPanels::tell(&mut panels, Ability::Repair, panel.document.is_some());
}
