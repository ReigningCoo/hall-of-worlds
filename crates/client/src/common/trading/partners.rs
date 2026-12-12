//! Who can be traded with now, as the trade window's dropdown lists them
//! (`trade` keeps it, open or not), and asking the window to open on one of
//! them (chat's `/trade`).

use bevy::prelude::*;
use shared::id::Id;

/// Someone near enough to trade with: a shop's keeper, a player or an NPC.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TradePartner {
    pub with: Id,
    /// As the dropdown names them ("Mara Tull, baker", "Human 2").
    pub name: String,
    /// A player set never to trade: greyed out, not to be chosen.
    pub never: bool,
}

/// Everyone near enough to trade with, in the dropdown's order: players,
/// shops, NPCs, each nearest first. Kept every frame while playing.
#[derive(Resource, Default, Debug, Clone, PartialEq, Eq)]
pub struct TradePartners {
    pub list: Vec<TradePartner>,
    /// Something is in the trade open, either side, or the receive box holds
    /// anything: no one else can be chosen (the dropdown is locked).
    pub busy: bool,
}

/// Open the trade window (if closed) and ask to trade with this partner, as
/// choosing them in its dropdown does.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenTradeWith(pub Id);
