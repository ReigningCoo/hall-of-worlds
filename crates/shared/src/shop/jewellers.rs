//! What jewellers and gem cutters sell (jewellery plan PR 1), and what their
//! new stock is asked to be: a jeweller's ingots silver or gold
//! (`stock::jewellers_ingot`), and half a gem cutter's gems rough, the rest
//! rolled as usual.

use crate::item::ItemKind;
use crate::item_form::{Cut, RollRequest};
use crate::rng::Seed;
use crate::site::BuildingKind;

/// A jeweller's: rings, necklaces and vessels; jewellery's tools with
/// Smithing's Crucible and Draw Plate, and silver and gold ingots.
pub(super) const JEWELLER: &[(ItemKind, u64)] = &[
    (ItemKind::Ring, 2),
    (ItemKind::Necklace, 1),
    (ItemKind::Vessel, 1),
    (ItemKind::Ingot, 2),
    (ItemKind::JewellersHammer, 1),
    (ItemKind::Pliers, 1),
    (ItemKind::Blowpipe, 1),
    (ItemKind::Graver, 1),
    (ItemKind::Burnisher, 1),
    (ItemKind::SmithsCrucible, 1),
    (ItemKind::DrawPlate, 1),
];

/// A gem cutter's: rings and necklaces, loose gems (half of them rough) and
/// abrasives.
pub(super) const GEM_CUTTER: &[(ItemKind, u64)] = &[
    (ItemKind::Ring, 1),
    (ItemKind::Necklace, 1),
    (ItemKind::Gem, 4),
    (ItemKind::Abrasive, 2),
];

/// In percent: how many of a gem cutter's gems are rough (uncut), for
/// players to cut themselves.
const ROUGH_PERCENT: u64 = 50;

/// What a new item of `item`'s kind in a jeweller's or gem cutter's stock is
/// asked to be, or `None` to leave it to the usual rules.
pub(super) fn jewellery_request(
    shop: BuildingKind,
    item: ItemKind,
    seed: Seed,
) -> Option<RollRequest> {
    match (shop, item) {
        (BuildingKind::Jeweller, ItemKind::Ingot) => Some(RollRequest {
            material: Some(crate::stock::jewellers_ingot(seed)),
            ..RollRequest::NONE
        }),
        (BuildingKind::GemCutter, ItemKind::Gem) => {
            let rough = seed.derive("shop gem").value() % 100 < ROUGH_PERCENT;
            Some(RollRequest {
                gem_cut: rough.then_some(Cut::Uncut),
                ..RollRequest::NONE
            })
        }
        _ => None,
    }
}
