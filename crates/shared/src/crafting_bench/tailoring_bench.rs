//! Tailoring's benches (tailoring plan PR 4): the Spinning Wheel, Loom and
//! Tailor's Table, all wooden. The Spinning Wheel (1 × 1) has its own wheel,
//! spinning faster and finer than a carried Spindle (owner's), with places
//! for Cards and a Spindle; the Loom (1 × 2) has its own broad loom, the
//! only way to weave wide cloth and velvet, brocade and damask (owner's);
//! the Tailor's Table (1 × 2) holds the Shears, Needle and Vat, with storage
//! for cloth, thread and work pieces. Which sites have them, and towns'
//! virtual tailor's workshop (all three).

use crate::item::ItemKind;
use crate::poi::PoiKind;

/// The tools a Spinning Wheel holds, one place each, in order: Cards and a
/// Spindle (for plying, or spinning by hand beside it).
pub const SPINNING_WHEEL_TOOLS: [ItemKind; 2] = [ItemKind::Cards, ItemKind::Spindle];

/// The tools a Tailor's Table holds, one place each, in order: the Shears,
/// Needle and Vat.
pub const TAILOR_TABLE_TOOLS: [ItemKind; 3] = [ItemKind::Shears, ItemKind::Needle, ItemKind::Vat];

/// How likely a site of `kind` is to have a Spinning Wheel, in percent
/// (Claude's first guesses): farms spin their own wool and flax, castles
/// and towers their households'.
pub fn spinning_wheel_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Farm => 50,
        PoiKind::Castle | PoiKind::Fort => 40,
        PoiKind::StoneTower | PoiKind::WoodenTower => 25,
        _ => 0,
    }
}

/// How likely a site of `kind` is to have a Loom, in percent (Claude's first
/// guesses): a broad loom is a big thing, so fewer than spinning wheels.
pub fn loom_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Castle => 40,
        PoiKind::Farm => 30,
        PoiKind::Fort | PoiKind::StoneTower | PoiKind::WoodenTower => 15,
        _ => 0,
    }
}

/// How likely a site of `kind` is to have a Tailor's Table, in percent
/// (Claude's first guesses): castles keep their household clothed.
pub fn tailor_table_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Castle => 50,
        PoiKind::Fort | PoiKind::StoneTower | PoiKind::WoodenTower => 25,
        PoiKind::Farm => 20,
        _ => 0,
    }
}

/// Whether a site of `kind` gives a virtual tailor's workshop (a Spinning
/// Wheel, Loom and Tailor's Table, every tool at Common, none to take), as
/// `town_hearth` a virtual hearth: towns, whose tailors' buildings can't be
/// entered.
pub fn town_tailor(kind: PoiKind) -> bool {
    super::town_hearth(kind)
}

/// The tools a town's virtual tailor's workshop has, at Common quality: the
/// Spinning Wheel's and the Tailor's Table's.
pub fn town_tailor_tools() -> Vec<ItemKind> {
    [SPINNING_WHEEL_TOOLS.as_slice(), &TAILOR_TABLE_TOOLS].concat()
}
