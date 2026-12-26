//! What the arena sees of each of its bots at a tick (filled in by the
//! server's `connections`, which keeps them).

use shared::id::Id;

use crate::storage::SiteId;

/// One bot as the arena sees it at a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BotView {
    /// Its character's id, the id mobs know it by.
    pub id: Id,
    /// The level it is on and where, if on one; `None` once it has been killed,
    /// wherever it woke.
    pub on: Option<((SiteId, u32), (i64, i64))>,
    /// Health and Mana left, per mille.
    pub health: u16,
    pub mana: u16,
    /// Something it asked for is still waiting or winding up.
    pub busy: bool,
    /// How many maps it has been put on, for numbering its moves.
    pub map: u32,
}
