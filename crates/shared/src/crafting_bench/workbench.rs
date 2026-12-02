//! Workbenches (woodwork plan PR 1): the woodworking tools a Workbench
//! holds, which sites have one, and towns' virtual one. Its Lathe is the
//! bench's own, as a hearth's Oven (owner's: only at a Workbench).

use crate::item::ItemKind;
use crate::poi::PoiKind;

/// The woodworking tools a Workbench holds, one place each, in order: the
/// Saw, Axe (any one-handed axe), Froe, Drawknife, Chisel and Mallet
/// (blunt weapons' Mallet, a Hammer by kind); `woodwork::Tool`.
pub const WORKBENCH_TOOLS: [ItemKind; 6] = [
    ItemKind::Saw,
    ItemKind::Axe,
    ItemKind::Froe,
    ItemKind::Drawknife,
    ItemKind::Chisel,
    ItemKind::Hammer,
];

/// How likely a site of `kind` is to have Workbenches, in percent (Claude's
/// first guesses): wooden buildings, farms, towers and castles.
pub fn workbench_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::WoodenTower | PoiKind::Farm => 60,
        PoiKind::Castle => 50,
        PoiKind::RedRoofCottage | PoiKind::GreyRoofCottage | PoiKind::SnowyCottage => 40,
        PoiKind::StoneTower | PoiKind::ThatchedHut | PoiKind::StiltHut | PoiKind::GreenStiltHut => {
            30
        }
        _ => 0,
    }
}

/// Whether a site of `kind` gives a virtual Workbench, as `town_hearth` a
/// virtual hearth: towns, whose buildings can't be entered. Every tool
/// (`town_workbench_tools`) and its Lathe, none of them to take.
pub fn town_workbench(kind: PoiKind) -> bool {
    super::town_hearth(kind)
}

/// The tools a town's virtual Workbench has, at Common quality.
pub fn town_workbench_tools() -> &'static [ItemKind] {
    &WORKBENCH_TOOLS
}
