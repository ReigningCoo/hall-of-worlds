//! Orders in the menu of choices (`common::FabMenu`) on one of the player's
//! own companions (`OwnCompanion`): Stance ▸ with every stance, always in the
//! same places, the one it holds greyed; Character, opening its own
//! Character panel (companions' home plan PR 8, `sheet/`); and Companions,
//! opening the panel.

use bevy::prelude::*;
use shared::companion::{CompanionAsk, Stance};
use shared::protocol::ClientMessage;

use crate::common::companions::{
    OpenCompanionSheet, OpenCompanionsPanel, OwnCompanions, stance_icon, stance_name, stance_tip,
};
use crate::common::fab_slot;
use crate::common::{FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing};
use crate::connection::ToServer;

const STANCE: &str = "companion.stance";
const COMPANIONS: &str = "companion.panel";
const SHEET: &str = "companion.sheet";

/// The menu key for a stance.
pub(super) fn stance_key(stance: Stance) -> String {
    let at = Stance::ALL.iter().position(|&one| one == stance);
    format!("{STANCE}.{}", at.unwrap_or_default())
}

/// The stance a menu key names.
pub(super) fn stance_of_key(key: &str) -> Option<Stance> {
    let at = key
        .strip_prefix("companion.stance.")?
        .parse::<usize>()
        .ok()?;
    Stance::ALL.get(at).copied()
}

/// Each stance's item, the one it holds (`now`) greyed.
pub(super) fn stance_items(now: Option<Stance>) -> Vec<FabItem> {
    (Stance::ALL.iter().enumerate())
        .map(|(slot, &stance)| {
            let icon = FabIcon::Icon(stance_icon(stance));
            let item = FabItem::new(stance_key(stance), icon, stance_name(stance), slot as u16);
            let state = match Some(stance) == now {
                true => FabState::Unable(format!("Already: {}", stance_tip(stance))),
                false => FabState::Ready,
            };
            item.in_group(STANCE).with_state(state)
        })
        .collect()
}

/// Offers Stance ▸ and Companions on one of the player's own companions.
pub(super) fn offer_orders(mut menu: ResMut<FabMenu>, owned: Res<OwnCompanions>) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::OwnCompanion)) else {
        return;
    };
    let FabThing::Creature(id) = target.thing else {
        return;
    };
    let now = owned.get(id).map(|one| one.companion.stance);
    let icon = FabIcon::Icon("delapouite/flag-objective");
    menu.offer(FabItem::new(STANCE, icon, "Stance", fab_slot::STANCE));
    for item in stance_items(now) {
        menu.offer(item);
    }
    let icon = FabIcon::Icon("delapouite/person");
    menu.offer(FabItem::new(SHEET, icon, "Character", fab_slot::SHEET));
    let icon = FabIcon::Icon("delapouite/meeple-group");
    menu.offer(FabItem::new(
        COMPANIONS,
        icon,
        "Companions",
        fab_slot::COMPANIONS,
    ));
}

/// A stance picked: asked of the server; Companions opens the panel.
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    mut to_server: MessageWriter<ToServer>,
    mut open: MessageWriter<OpenCompanionsPanel>,
    mut sheets: MessageWriter<OpenCompanionSheet>,
) {
    for chosen in chosen.read() {
        if chosen.key == COMPANIONS {
            open.write(OpenCompanionsPanel);
            continue;
        }
        if let (SHEET, FabThing::Creature(who)) = (chosen.key.as_str(), chosen.target.thing) {
            sheets.write(OpenCompanionSheet(who));
            continue;
        }
        let (FabThing::Creature(who), Some(stance)) =
            (chosen.target.thing, stance_of_key(&chosen.key))
        else {
            continue;
        };
        let ask = CompanionAsk::Stance { who, stance };
        to_server.write(ToServer(ClientMessage::Companion(ask)));
    }
}
