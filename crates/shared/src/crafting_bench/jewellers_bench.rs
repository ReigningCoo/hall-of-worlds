//! Jewellery's benches (jewellery plan PR 1): the Jeweller's Bench (wooden,
//! 1 × 2, the seven carried tools, a small charcoal furnace lit with
//! kindling) and the Lapidary Wheel (wooden, 1 × 1, its own Lap, storage for
//! abrasives); which sites have one, and towns' virtual ones where a town has
//! a Jeweller or a Gem Cutter.

use crate::item::ItemKind;
use crate::poi::PoiKind;
use crate::site::BuildingKind;

/// The tools a Jeweller's Bench holds, one place each, in order: Smithing's
/// Crucible and Draw Plate, then the Jeweller's Hammer, Pliers, Blowpipe,
/// Graver and Burnisher (`jewellery::Tool`).
pub const JEWELLERS_BENCH_TOOLS: [ItemKind; 7] = [
    ItemKind::SmithsCrucible,
    ItemKind::DrawPlate,
    ItemKind::JewellersHammer,
    ItemKind::Pliers,
    ItemKind::Blowpipe,
    ItemKind::Graver,
    ItemKind::Burnisher,
];

/// How likely a site of `kind` is to have a Jeweller's Bench, in percent
/// (owner: castles rarely, and towers; numbers Claude's first guesses).
pub fn jewellers_bench_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Castle => 10,
        PoiKind::StoneTower => 15,
        PoiKind::WoodenTower => 10,
        _ => 0,
    }
}

/// How likely a site of `kind` is to have a Lapidary Wheel, in percent (as
/// the Jeweller's Bench's, a little rarer).
pub fn lapidary_wheel_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Castle => 5,
        PoiKind::StoneTower => 10,
        PoiKind::WoodenTower => 5,
        _ => 0,
    }
}

/// Whether a site of `kind` whose shops are `shops` gives a virtual
/// Jeweller's Bench (owner): a town with a Jeweller. Always lit, with every
/// tool (`town_jewellers_bench_tools`), none of them to take.
pub fn town_jewellers_bench(kind: PoiKind, shops: &[BuildingKind]) -> bool {
    super::town_hearth(kind) && shops.contains(&BuildingKind::Jeweller)
}

/// Whether a site of `kind` whose shops are `shops` gives a virtual Lapidary
/// Wheel (owner): a town with a Gem Cutter.
pub fn town_lapidary_wheel(kind: PoiKind, shops: &[BuildingKind]) -> bool {
    super::town_hearth(kind) && shops.contains(&BuildingKind::GemCutter)
}

/// The tools a town's virtual Jeweller's Bench has, at Common quality.
pub fn town_jewellers_bench_tools() -> &'static [ItemKind] {
    &JEWELLERS_BENCH_TOOLS
}
