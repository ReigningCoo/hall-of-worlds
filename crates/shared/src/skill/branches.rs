//! The tree as written: one file per top level, in the order they are shown.

mod athletics;
mod combat;
mod crafting;
mod defence;
mod gathering;
mod lore;
mod magic;
mod runes;
mod social;
mod stealth;
mod survival;

use super::draft::Draft;

/// The top levels, in order, the hidden one last.
pub(super) const TOP: [&Draft; 10] = [
    &combat::COMBAT,
    &magic::MAGIC,
    &athletics::ATHLETICS,
    &stealth::STEALTH,
    &survival::SURVIVAL,
    &gathering::GATHERING,
    &crafting::CRAFTING,
    &social::SOCIAL,
    &lore::LORE,
    &runes::RUNES,
];
