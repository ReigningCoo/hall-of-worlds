//! Trap items in shops (traps plan PR 10): a blacksmith's are Smithing's
//! (jaw traps, spike traps, caltrops, arrow traps, needles), a
//! leatherworker's Leatherwork's (snares, tripwires), each picked from the
//! item's seed.

use crate::item::ItemKind;
use crate::item_form::RollRequest;
use crate::rng::Seed;
use crate::site::BuildingKind;
use crate::trap::{TrapCraft, is_trap_kind, pieces_made_by};

/// The request a shop's new trap item is made by, if it is one the shop's
/// craft makes.
pub(super) fn trap_request(shop: BuildingKind, item: ItemKind, seed: Seed) -> Option<RollRequest> {
    if !is_trap_kind(item) {
        return None;
    }
    let craft = match shop {
        BuildingKind::Blacksmith => TrapCraft::Smithing,
        BuildingKind::Leatherworker => TrapCraft::Leatherwork,
        _ => return None,
    };
    let pieces: Vec<_> = (pieces_made_by(craft).into_iter())
        .filter(|piece| piece.kind() == item)
        .collect();
    if pieces.is_empty() {
        return None;
    }
    let mut rng = seed.derive("shop trap").rng();
    let at = rng.range_u64(0, pieces.len() as u64) as usize;
    Some(RollRequest {
        trap: Some(pieces[at]),
        ..RollRequest::NONE
    })
}
