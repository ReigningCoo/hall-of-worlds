//! The server's word on the open companion (`CompanionNews::Sheet`): kept,
//! its grids told what it wears and carries, and whether its things may be
//! changed now (`common::companions::TheirGear`).

use bevy::prelude::*;
use shared::companion::{CompanionNews, CompanionSheet};
use shared::item::Item;
use shared::protocol::ServerMessage;

use super::state::SheetPanel;
use crate::common::companions::TheirGear;
use crate::connection::FromServer;

pub(super) fn hear_sheets(
    mut from_server: MessageReader<FromServer>,
    mut panel: ResMut<SheetPanel>,
    mut their: ResMut<TheirGear>,
) {
    for FromServer(message) in from_server.read() {
        let ServerMessage::Companion(CompanionNews::Sheet(sheet)) = message else {
            continue;
        };
        let Some(open) = panel.0.as_mut().filter(|open| open.who == sheet.who) else {
            continue;
        };
        let (worn, pack) = gear_of(sheet);
        let [(worn_grid, _), (pack_grid, _)] = &mut open.grids;
        worn_grid.heard(&worn);
        pack_grid.heard(&pack);
        their.set_if_neq(TheirGear {
            who: Some(sheet.who),
            editable: sheet.editable,
        });
        open.sheet = Some(sheet.as_ref().clone());
        open.dirty = true;
    }
}

/// What it wears, and what is in its pack (bags with what is in them): a
/// pet's is what its worn tack holds (PR 9, `shared::tack`).
pub(super) fn gear_of(sheet: &CompanionSheet) -> (Vec<Item>, Vec<Item>) {
    let Some(gear) = &sheet.gear else {
        return (Vec::new(), Vec::new());
    };
    let tack = (gear.worn.iter().find(|worn| worn.tack().is_some())).map(|tack| &tack.contents);
    let tack = tack.into_iter().flatten();
    let pack = (gear.items.iter().chain(tack)).map(|placed| placed.item.clone());
    (gear.worn.clone(), pack.collect())
}
