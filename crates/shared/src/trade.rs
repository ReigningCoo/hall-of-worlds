//! Trading (trading plan PR 3, `docs/context/design/items.md`): the rules every
//! trade goes by, so the client can say beforehand what the server will do.
//!
//! - Nothing moves until a trade is completed: what is offered stays where it
//!   is, and closing, walking out of reach, leaving the level or going resets
//!   everything (owner).
//! - Shops buy at 50% of an item's value (`shared::value`) and sell at 150%,
//!   town standing and the Trading skill each moving both by up to 25%
//!   (`Rates`); what a shop doesn't normally sell it pays a further 50% less
//!   for (`price.rs`), each thing in a bag by its own kind. It always keeps
//!   at least 5% each way (owner).
//! - Coins are paid and change given automatically on completing, highest
//!   coins first, over the carry limit if need be (`item::inventory::pay`).
//!   Paying more than is due is a tip, less is haggling (`settle.rs`).
//! - What is bought lies in the Buying box (`buying.rs`) until completed,
//!   then goes wherever it fits in the inventory, the rest into the receive
//!   box.
//! - Trades between characters (`between.rs`): each side up to 8 × 8, settled
//!   once both are locked in, into the other's receive box (`received.rs`).
//! - What is sold or offered is a share of what is carried (`share.rs`): an
//!   item even from inside a stack, or a number from a counted one, followed
//!   as the inventory is stacked and sorted.
//! - Any change to either side, or to anything offered (`unchanged.rs`),
//!   unlocks both, and locking in names the trade's version it is for.
//! - The Way Inn's barkeeps sell a short menu of drinks as a shop does
//!   (`bar.rs`).

mod bar;
mod between;
mod buying;
mod complete;
mod follow;
mod price;
mod rates;
mod received;
mod settle;
mod share;
mod shop_trade;
mod unchanged;

pub use bar::{BAR_SHOP, bar_menu};
pub use between::{Between, Offer, SIDE_CELLS, Side, for_trade};
pub use buying::{BUYING_COLUMNS, BUYING_ROWS, BoxPlace};
pub use complete::{Completed, complete};
pub use price::{NOT_SOLD_PERCENT, normally_sold, shop_asks, shop_pays, shop_pays_for};
pub use rates::{KEEPS_PERCENT, MOST_SKILL, MOST_STANDING, Rates, skill_percent, standing_percent};
pub use received::{Place, Received, TradingSetting};
pub use settle::{HAGGLE_PERCENT, Payment, TIP_PERCENT, TRADE_PRACTICE, due, haggle_room, judge};
pub use share::{Share, follow_shares};
pub use shop_trade::{Refusal, ShopTrade, Totals, for_sale};
pub use unchanged::unchanged;

use crate::spot::{CELL_SPAN, Spot};

/// How far apart, in cells, two sides of a trade may be: a shop's door
/// counts as where it is.
pub const REACH_CELLS: u64 = 5;

/// The same in units (`spot`).
pub const REACH: u64 = REACH_CELLS * CELL_SPAN as u64;

/// Whether someone at `at` is near enough to the door in cell `door` to
/// trade with its shop. Both sides go by it.
pub fn shop_in_reach(at: Spot, door: (i64, i64)) -> bool {
    at.distance(Spot::middle_of(door)) <= REACH
}

/// Whether two characters at `a` and `b` are near enough to trade.
pub fn in_reach(a: Spot, b: Spot) -> bool {
    a.distance(b) <= REACH
}

#[cfg(test)]
mod bar_tests;
#[cfg(test)]
mod between_tests;
#[cfg(test)]
mod buying_tests;
#[cfg(test)]
mod share_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unchanged_tests;
