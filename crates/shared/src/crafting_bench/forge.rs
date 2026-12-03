//! Forges (smithing plan PR 1): the tools a Forge holds, which sites have
//! one, and towns' virtual one. A Forge is of stone, fired as a hearth is
//! (lit and fed with kindling, or always lit in a household), and its heat
//! is what Smithing's hot steps need (`smithing::Step::is_hot`).

use crate::item::ItemKind;
use crate::poi::PoiKind;

/// The tools a Forge holds, one place each, in order: the full Anvil, the
/// Slack Tub and the Grindstone, which live only on a forge (owner's). The
/// rest of a smith's tools are carried.
pub const FORGE_TOOLS: [ItemKind; 3] = [ItemKind::Anvil, ItemKind::SlackTub, ItemKind::Grindstone];

/// How likely a site of `kind` is to have Forges, in percent: castles and
/// forts (owner's).
pub fn forge_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Castle | PoiKind::Fort => 100,
        _ => 0,
    }
}

/// Whether a site of `kind` gives a virtual Forge, as `town_hearth` a
/// virtual hearth (owner's): towns, whose buildings can't be entered. Always
/// lit, with every tool (`town_forge_tools`), none of them to take.
pub fn town_forge(kind: PoiKind) -> bool {
    super::town_hearth(kind)
}

/// The tools a town's virtual Forge has, at Common quality.
pub fn town_forge_tools() -> &'static [ItemKind] {
    &FORGE_TOOLS
}
