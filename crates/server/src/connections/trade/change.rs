//! Changing an open trade: something put in the Buying box (or moved in
//! it) or back in the stock, something to sell added or taken back, or what
//! to pay. Each change is checked as it comes, so the trade the client
//! is told of is one that could be completed now.

use shared::protocol::TradeAsk;
use shared::trade::{Refusal, Share, ShopTrade, for_sale};

use super::terms_rates;
use crate::connections::Client;
use crate::sites::ShopTerms;

/// The trade after `ask`, or why not.
pub(super) fn changed(
    client: &mut Client,
    trade: &ShopTrade,
    terms: &ShopTerms,
    ask: TradeAsk,
) -> Result<ShopTrade, Refusal> {
    let mut trade = trade.clone();
    // What has gone, from what is carried or from the stock, is out of it
    // already, so taking things out is never refused for something else.
    trade.follow(&client.inventory, &client.inventory);
    trade
        .buying
        .retain(|buy| terms.stock.iter().any(|item| item.id == buy.item));
    match ask {
        TradeAsk::Buy { item, at } => trade.buy(item, at, &terms.stock)?,
        TradeAsk::Unbuy { item } => trade.unbuy(item),
        TradeAsk::Sell { item, count } => {
            if trade.has(item) {
                return Err(Refusal::AlreadyIn);
            }
            let share = Share { item, count };
            let found = client
                .inventory
                .share_of(share)
                .ok_or(Refusal::NotCarried)?;
            if found.holds_locked() {
                return Err(Refusal::Locked);
            }
            if !terms.buys() || !for_sale(&found) || !client.may_take_off(item) {
                return Err(Refusal::NotForSale);
            }
            trade.selling.push(share);
        }
        TradeAsk::Unsell { item } => trade.selling.retain(|one| one.item != item),
        TradeAsk::Pay(paying) => trade.paying = paying,
        TradeAsk::Complete | TradeAsk::Close | TradeAsk::Clear => {}
        // Trades with characters', and the receive box's (`trade.rs`).
        TradeAsk::Offer(_)
        | TradeAsk::Lock { .. }
        | TradeAsk::Unlock
        | TradeAsk::Answer { .. }
        | TradeAsk::Take(_)
        | TradeAsk::TakeAll => return Err(Refusal::NotHere),
    }
    let rates = terms_rates(client, terms);
    let totals = trade.totals(&terms.stock, &client.inventory, rates, terms.kind)?;
    // Nothing bought that can't be paid for (unlocked coins + sales − buys).
    let coins = client.inventory.coins_to_spend();
    if !trade.buying.is_empty() && !totals.affordable(coins, None) {
        return Err(Refusal::CantAfford);
    }
    Ok(trade)
}
