//! Reloading, as data both sides use (ranged weapons plan PR 2): fetching the
//! next shot (quick from a belt holder, much slower from the pack) and, for a
//! crossbow, spanning it, by hand or with the best spanning tool tied to the
//! belt. Tools only shorten spanning and are never needed (owner,
//! 2026-11-30): spanning the heaviest crossbow by hand is just very slow.
//! Times in milliseconds, first guesses after the research's shots a minute;
//! the shooting rules (PR 4) put them in play and tune them.

use super::{AmmoFrom, Family, RangedForm, Spanning};
use crate::creature::Size;
use crate::item::{Inventory, ItemKind};

/// How many times longer fetching takes from the pack than from the belt.
pub const PACK_TIMES: u32 = 4;
/// Working a repeating crossbow's lever, which spans it and drops in a bolt.
const LEVER_MS: u32 = 1500;

/// The spanning tools, each its own belt tool (`ItemDef::belt_tool`), with
/// the class it belongs to: how much it eases the pull (`Spanning::advantage`)
/// and how long it takes to put on and work besides.
pub const SPANNING_TOOLS: [(ItemKind, Spanning, u32); 4] = [
    (ItemKind::BeltHook, Spanning::BeltHook, 4000),
    (ItemKind::GoatsFoot, Spanning::GoatsFoot, 4500),
    (ItemKind::Windlass, Spanning::Windlass, 20000),
    (ItemKind::Cranequin, Spanning::Cranequin, 15000),
];
/// Spanning by hand: so long besides the pull.
const HAND_MS: u32 = 4000;
/// The pull: a kgf of draw squared over this times the tool's advantage, so
/// heavy draws grow very slow by hand (a 340 kgf arbalest 42 s) and stay
/// workable with a windlass (25 s) or cranequin (19 s).
const PULL_DIVISOR: u32 = 3;

impl Spanning {
    /// The tool item made for this class, if it has one.
    pub fn tool(self) -> Option<ItemKind> {
        (SPANNING_TOOLS.iter())
            .find(|&&(_, class, _)| class == self)
            .map(|&(kind, _, _)| kind)
    }

    /// The class a spanning tool item works as.
    pub fn of_tool(kind: ItemKind) -> Option<Self> {
        (SPANNING_TOOLS.iter())
            .find(|&&(tool, _, _)| tool == kind)
            .map(|&(_, class, _)| class)
    }
}

/// How long fetching the next shot takes from the belt: nocking an arrow,
/// laying a bolt, cupping a stone, loading a dart. From the pack it is
/// `PACK_TIMES` as long. Nothing for what is thrown itself.
pub const fn fetch_ms(family: Family, from: AmmoFrom) -> u32 {
    let belt = match family {
        Family::Bow | Family::Blowgun => 1000,
        Family::Crossbow => 1500,
        Family::Sling | Family::SpearThrower => 2000,
        _ => 0,
    };
    match from {
        AmmoFrom::Belt => belt,
        AmmoFrom::Pack => belt * PACK_TIMES,
    }
}

/// How long spanning a crossbow of `draw` kgf takes with `tools` tied to the
/// belt: the quickest of by hand and each tool. Nothing for what isn't a
/// crossbow; a repeating crossbow's lever is always quick.
pub fn span_ms(spanning: Option<Spanning>, draw: u16, tools: &[ItemKind]) -> u32 {
    let Some(spanning) = spanning else {
        return 0;
    };
    if spanning == Spanning::Lever {
        return LEVER_MS;
    }
    // In u64: a giant's draw squared passes u32.
    let pull = |advantage: u16| {
        let pull = u64::from(draw).pow(2) / u64::from(PULL_DIVISOR * u32::from(advantage));
        pull.min(u64::from(u32::MAX / 2)) as u32
    };
    let by_hand = HAND_MS.saturating_add(pull(1));
    (SPANNING_TOOLS.iter())
        .filter(|(kind, _, _)| tools.contains(kind))
        .map(|&(_, class, ms)| ms.saturating_add(pull(class.advantage())))
        .fold(by_hand, u32::min)
}

/// The spanning tools tied to the belt.
pub fn tied_tools(inventory: &Inventory) -> Vec<ItemKind> {
    (inventory.bag_slots.iter())
        .map(|bag| bag.kind)
        .filter(|&kind| Spanning::of_tool(kind).is_some())
        .collect()
}

/// How long reloading `weapon` (made at `size`) takes with its next shot
/// coming `from` there: spanning it, then fetching the shot.
pub fn reload_ms(weapon: &RangedForm, size: Size, from: AmmoFrom, tools: &[ItemKind]) -> u32 {
    let span = span_ms(weapon.spanning, weapon.draw_at(size), tools);
    span.saturating_add(fetch_ms(weapon.family(), from))
}
