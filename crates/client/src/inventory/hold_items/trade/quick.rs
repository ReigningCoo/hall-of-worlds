//! A right-click (by touch, two taps) while trading (trading tweaks PR 3,
//! owner): in place of the usual quick move, something carried goes into the
//! trade (sold, or offered in the first free place on the own side), or out
//! of it again if it is in already; something on either side comes out of the
//! trade; and a shop's stock goes into the Buying box's first free place
//! (`TradeAsk::Buy` with no place, growing the box), or out of it again if
//! it is being bought already (final trade tweaks). The server says how it
//! stands after; nothing is shown before.

use shared::item::Inventory;
use shared::protocol::{ClientMessage, TradeAsk};
use shared::trade::Share;

use super::super::super::hold::QuickFrom;
use super::super::Outbox;
use crate::common::{Trading, buying_box, own_side};
use crate::connection::ToServer;

/// Does the quick move in the trade, if one is open and this is for it:
/// `true` if it was (even when nothing could be done).
pub(in crate::inventory::hold_items) fn quick_in_trade(
    from: &QuickFrom,
    carried: &Inventory,
    out: &mut Outbox,
) -> bool {
    let trading = &out.trading;
    let Some(with) = trading.with else {
        return false;
    };
    let ask = match *from {
        QuickFrom::Ground(_) | QuickFrom::Bench { .. } => return false,
        // Only what lies in a grid, not in the bin, not worn.
        QuickFrom::Carried(id) if carried.in_bin(id) || carried.placed(id).is_none() => {
            return false;
        }
        // Anything of it in the trade comes out; else all of it goes in.
        QuickFrom::Carried(id) => {
            let Some(item) = carried.find(id) else {
                return true;
            };
            let sold = trading.sold_of(item);
            let asks = match sold.is_empty() {
                true => sharing(&Share::whole(item), trading, carried),
                false => (sold.iter())
                    .map(|share| TradeAsk::Unsell { item: share.item })
                    .collect(),
            };
            for ask in asks {
                out.to_server.write(ToServer(ClientMessage::Trade(ask)));
            }
            return true;
        }
        QuickFrom::Stock { with: from, item } if from == own_side() => {
            Some(TradeAsk::Unsell { item })
        }
        QuickFrom::Stock { with: from, item } if from == buying_box() => {
            Some(TradeAsk::Unbuy { item })
        }
        // Stock already being bought (its copy in the Buying box): back out.
        QuickFrom::Stock { with: from, item }
            if from == with && trading.has_stock() && trading.bought(item).is_some() =>
        {
            Some(TradeAsk::Unbuy { item })
        }
        QuickFrom::Stock { with: from, item } if from == with && trading.has_stock() => {
            Some(TradeAsk::Buy { item, at: None })
        }
        // Another grid (the receive box, a character's side): nothing.
        QuickFrom::Stock { .. } => None,
    };
    if let Some(ask) = ask {
        out.to_server.write(ToServer(ClientMessage::Trade(ask)));
    }
    true
}

/// The asks putting these shares of what is carried in the trade: sold to a
/// shop, or offered to a character, each in the first free place on the own
/// side after those before it. None while still asking them.
pub(in crate::inventory::hold_items) fn sharing(
    shares: &[Share],
    trading: &Trading,
    carried: &Inventory,
) -> Vec<TradeAsk> {
    let Some(between) = &trading.between else {
        if trading.asking {
            return Vec::new();
        }
        let sell = |share: &Share| TradeAsk::Sell {
            item: share.item,
            count: share.count,
        };
        return shares.iter().map(sell).collect();
    };
    let mut side = between.mine.clone();
    let mut asks = Vec::new();
    for &share in shares {
        let Some(offer) = side.first_free(share, carried) else {
            continue;
        };
        if side.offer(offer, carried).is_ok() {
            asks.push(TradeAsk::Offer(offer));
        }
    }
    asks
}
