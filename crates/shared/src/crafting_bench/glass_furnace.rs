//! The Glass Furnace (glass and pottery plan PR 2): stone, 1 × 3, fired by
//! kindling as a hearth is, a place for each glassblowing tool and its own
//! lehr; which sites have one, and towns' virtual one by their Glassworks.

use crate::item::ItemKind;
use crate::poi::PoiKind;
use crate::site::BuildingKind;

/// The tools a Glass Furnace holds, one place each, in order: the Glass
/// Pot, Blowing Iron, Jacks and Pontil (`glassblowing::Tool`).
pub const GLASS_FURNACE_TOOLS: [ItemKind; 4] = [
    ItemKind::GlassPot,
    ItemKind::BlowingIron,
    ItemKind::Jacks,
    ItemKind::Pontil,
];

/// How likely a site of `kind` is to have a Glass Furnace, in percent
/// (owner: some castles and towers; glass and pottery plan PR 4, numbers
/// Claude's first guesses): rarer than a potter's, as glass was a trade of
/// its own. Never in wooden towers: it is a stone furnace.
pub fn glass_furnace_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Castle => 10,
        PoiKind::StoneTower => 10,
        _ => 0,
    }
}

/// Whether a site of `kind` whose shops are `shops` gives a virtual Glass
/// Furnace (owner): a town with a Glassworks. Always lit, with every tool
/// (`town_glass_furnace_tools`), none of them to take.
pub fn town_glass_furnace(kind: PoiKind, shops: &[BuildingKind]) -> bool {
    super::town_hearth(kind) && shops.contains(&BuildingKind::Glassworks)
}

/// The tools a town's virtual Glass Furnace has, at Common quality.
pub fn town_glass_furnace_tools() -> &'static [ItemKind] {
    &GLASS_FURNACE_TOOLS
}
