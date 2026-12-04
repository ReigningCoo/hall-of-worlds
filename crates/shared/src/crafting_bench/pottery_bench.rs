//! Pottery's benches (glass and pottery plan PR 3): the Potter's Wheel
//! (wooden, 1 × 1, its wheel its own, a place for each carried pottery
//! tool) and the Kiln (stone, 1 × 2, fired by kindling as a hearth is and
//! lit for the work, its firing its own, so it holds no tools); which sites
//! have them, and towns' virtual ones by their Potter.

use crate::item::ItemKind;
use crate::poi::PoiKind;
use crate::site::BuildingKind;

/// The tools a Potter's Wheel holds, one place each, in order: the Wedging
/// Wire, Turning Tool and Glaze Mop (`pottery::Tool`).
pub const POTTERS_WHEEL_TOOLS: [ItemKind; 3] = [
    ItemKind::WedgingWire,
    ItemKind::TurningTool,
    ItemKind::GlazeMop,
];

/// How likely a site of `kind` is to have a Potter's Wheel, in percent
/// (owner: some castles and towers; glass and pottery plan PR 4, numbers
/// Claude's first guesses).
pub fn potters_wheel_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Castle => 15,
        PoiKind::StoneTower | PoiKind::WoodenTower => 10,
        _ => 0,
    }
}

/// How likely a site of `kind` is to have a Kiln, in percent (as the
/// Potter's Wheel's; never in wooden towers: it is a stone kiln).
pub fn kiln_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Castle => 15,
        PoiKind::StoneTower => 10,
        _ => 0,
    }
}

/// Whether a site of `kind` whose shops are `shops` gives a virtual
/// Potter's Wheel (owner): a town with a Potter, with every tool
/// (`town_potters_wheel_tools`), none of them to take.
pub fn town_potters_wheel(kind: PoiKind, shops: &[BuildingKind]) -> bool {
    super::town_hearth(kind) && shops.contains(&BuildingKind::Potter)
}

/// Whether a site gives a virtual Kiln, always lit: a town with a Potter.
pub fn town_kiln(kind: PoiKind, shops: &[BuildingKind]) -> bool {
    town_potters_wheel(kind, shops)
}

/// The tools a town's virtual Potter's Wheel has, at Common quality.
pub fn town_potters_wheel_tools() -> &'static [ItemKind] {
    &POTTERS_WHEEL_TOOLS
}
