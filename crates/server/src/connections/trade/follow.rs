//! Keeping a trade on what is carried (owner, 2026-12-17): what is sold or
//! offered stays carried and can still be moved, stacked and sorted, so after
//! every change to the inventory the trade follows it (`ShopTrade::follow`,
//! `Side::follow`): a counted stack merged into a look-alike is followed
//! there, what has gone drops out, and the client (with a character, both
//! sides) is told.

use shared::item::Inventory;
use shared::protocol::TradeNews;

use super::{DealAsk, tell};
use crate::connections::Client;

/// Whether a trade (with a shop or a character) is open: only then is the
/// inventory kept from before an item message.
pub(in crate::connections) fn trading(client: &Client) -> bool {
    client.trade.shop.is_some() || client.trade.dealing.is_some()
}

/// The trade follows what is carried, which was `before`. `false` if the
/// client has gone.
pub(in crate::connections) fn follow_carried(client: &mut Client, before: &Inventory) -> bool {
    let carried = &client.inventory;
    if let Some(dealing) = &mut client.trade.dealing
        && dealing.side.follow(before, carried)
    {
        // Both sides are told once messages are read (`deals.rs`).
        client.trade.asked.push(DealAsk::Followed);
    }
    let Some(trade) = &mut client.trade.shop else {
        return true;
    };
    if !trade.follow(before, carried) {
        return true;
    }
    let state = TradeNews::State(trade.clone());
    tell(client, state)
}
