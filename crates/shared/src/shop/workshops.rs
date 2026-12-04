//! What potters and glassworks sell (glass and pottery plan PR 1), and what
//! their new stock is asked to be made of. Glassworks sell Glassblowing's
//! tools (PR 2), potters Pottery's (PR 3).

use crate::item::ItemKind::{self, *};
use crate::item_form::RollRequest;
use crate::material::Material;
use crate::rng::Seed;
use crate::site::BuildingKind;

/// A potter's: clay (mostly earthenware), sand and grog to temper it,
/// glazes and colourants, and fired pottery: vessels, bowls, mortars, cupels
/// and crucibles; and the potter's tools.
pub(super) const POTTER: &[(ItemKind, u64)] = &[
    (Clay, 4),
    (Sand, 1),
    (Grog, 1),
    (Glaze, 2),
    (Colourant, 1),
    (Vessel, 3),
    (Bowl, 2),
    (MortarAndPestle, 1),
    (Cupel, 1),
    (SmithsCrucible, 1),
    (WedgingWire, 1),
    (TurningTool, 1),
    (GlazeMop, 1),
];

/// A glassworks': the batch (sand, soda, lime, colourants), glass stock (to
/// remelt as cullet or blow), and glassware: vessels, bottles, bowls and
/// Alchemy's glass apparatus; and the glassblower's tools.
pub(super) const GLASSWORKS: &[(ItemKind, u64)] = &[
    (Sand, 2),
    (Soda, 2),
    (Lime, 1),
    (Colourant, 1),
    (Glass, 3),
    (Vessel, 3),
    (Bottle, 2),
    (Bowl, 1),
    (Retort, 1),
    (Alembic, 1),
    (Pelican, 1),
    (GlassPot, 1),
    (BlowingIron, 1),
    (Jacks, 1),
    (Pontil, 1),
];

/// What a new ware or vessel in a potter's or glassworks' stock is made of
/// (none for anything else, or another shop): a potter's of fired clay
/// (bowls and mortars earthenware or stoneware, cupels earthenware,
/// crucibles stoneware), a glassworks' of glass.
pub(super) fn workshop_request(
    shop: BuildingKind,
    item: ItemKind,
    seed: Seed,
) -> Option<RollRequest> {
    let material = match (shop, item) {
        (BuildingKind::Potter | BuildingKind::Glassworks, Vessel) => {
            let vessels = crate::vessel::vessel_for_shop(shop);
            let mut rng = seed.derive("shop vessel").rng();
            let vessel = vessels[rng.range_u64(0, vessels.len() as u64) as usize];
            let material = crate::vessel::vessel_material_for_shop(shop, seed)
                .filter(|material| vessel.takes(*material));
            return Some(RollRequest {
                vessel: Some(vessel),
                material,
                ..RollRequest::NONE
            });
        }
        (BuildingKind::Potter, Bowl | MortarAndPestle) => {
            let options = [(Material::Earthenware, 3), (Material::Stoneware, 1)];
            seed.derive("shop ware").rng().pick_weighted(&options)
        }
        (BuildingKind::Potter, Cupel) => Material::Earthenware,
        (BuildingKind::Potter, SmithsCrucible) => Material::Stoneware,
        (BuildingKind::Glassworks, Bowl) => Material::Glass,
        _ => return None,
    };
    Some(RollRequest {
        material: Some(material),
        ..RollRequest::NONE
    })
}
