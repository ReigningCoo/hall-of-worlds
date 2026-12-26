//! A trade with a shop as both sides hold it: what the player is buying
//! (still the shop's until completed, where it lies in the Buying box,
//! `buying.rs`) and selling (still carried), and what they offer to pay. Its totals are worked out
//! the same way on both sides.

use serde::{Deserialize, Serialize};

use super::{Offer, Rates, Share, due, shop_asks, shop_pays_for};
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::site::BuildingKind;
use crate::value::{FINE_PER_COPPER, total};

/// A trade with the shop whose keeper is `with`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShopTrade {
    pub with: Id,
    /// What is being bought from its stock, in the order asked, and where it
    /// lies in the Buying box.
    pub buying: Vec<Offer>,
    /// What is being sold, still carried, in the order asked: shares of
    /// what is carried (an item even from inside a stack, or part of a
    /// counted one).
    pub selling: Vec<Share>,
    /// What the player offers to pay in copper (negative: to be paid), if
    /// not what is due: a tip or a haggle.
    pub paying: Option<i64>,
    /// With The Way Inn's folk (`trade::bar`): they buy nothing but empty
    /// vessels sold at the bar, back for their deposit (owner).
    #[serde(default)]
    pub bar: bool,
}

/// Why something in a trade was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    /// The shop no longer has it.
    NotStocked,
    /// The player no longer carries it.
    NotCarried,
    /// It can't be sold: coins, a quest item, something holding either, or
    /// something that won't come off.
    NotForSale,
    /// It is in the trade already.
    AlreadyIn,
    /// Offering less than the haggle allows.
    TooShort,
    /// Not carrying the coins, or only locked ones.
    CantAfford,
    /// No room for what is bought, or for the coins.
    NoRoom,
    /// Too far from the shop, or no trade is open with it.
    NotHere,
    /// Nothing to complete: nothing bought or sold, and nothing given.
    Nothing,
    /// They never trade (`TradingSetting::Never`), or this NPC doesn't.
    Never,
    /// They are trading with someone else, being asked, or have things
    /// waiting in their receive box.
    Busy,
    /// Things are waiting in the receive box: none can start until it is
    /// empty.
    Unclaimed,
    /// They said no to trading.
    Denied,
    /// No room for another pet bought: neither with them nor in a basket at
    /// The Way Inn (companions plan PR 7).
    NoRoomForPet,
    /// One's own hireling won't take it: nothing it would change into, and
    /// no room for it in its pack (companions plan PR 13, companions' home
    /// plan PR 3; someone escorted takes only coins).
    NotBetter,
    /// Locked by its owner, or holding something locked (companions' home
    /// plan PR 2): unlock it first.
    Locked,
    /// One's own hireling won't give it up: the taking would leave its
    /// morale too low (`companion::Companion::may_take`; companions'
    /// home plan PR 3).
    TooUnhappy,
    /// The trade changed since the player last saw it: they are shown it as
    /// it is, both sides unlocked.
    Changed,
}

/// A trade's sums: what the shop asks and pays in fine units, and what the
/// player pays in copper (`due`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Totals {
    pub asks: u64,
    pub pays: u64,
    pub due: i64,
}

impl Totals {
    /// Whether this many copper (`Inventory::coins_to_spend`) pays for it
    /// (coins + pending sales − pending buys).
    pub fn affordable(&self, coins: u64, paying: Option<i64>) -> bool {
        paying.unwrap_or(self.due) <= i64::try_from(coins).unwrap_or(i64::MAX)
    }
}

impl ShopTrade {
    /// A new trade, with nothing in it.
    pub fn new(with: Id) -> Self {
        Self {
            with,
            buying: Vec::new(),
            selling: Vec::new(),
            paying: None,
            bar: false,
        }
    }

    /// The same with nothing in it.
    pub fn cleared(&self) -> Self {
        Self {
            bar: self.bar,
            ..Self::new(self.with)
        }
    }

    /// Whether whoever it is with buys `item` at all.
    pub fn buys(&self, item: &Item) -> bool {
        for_sale(item) && (!self.bar || item.deposit_back().is_some())
    }

    /// Whether `item` is in it, either side.
    pub fn has(&self, item: Id) -> bool {
        self.selling.iter().any(|share| share.item == item)
            || self.buying.iter().any(|buy| buy.item == item)
    }

    /// Its sums, with the shop's `stock` and what the player carries: refused
    /// if anything in it has gone or can't be sold. Something sold inside
    /// something else sold is refused (it went with it).
    pub fn totals(
        &self,
        stock: &[Item],
        carried: &Inventory,
        rates: Rates,
        shop: BuildingKind,
    ) -> Result<Totals, Refusal> {
        let mut asks = 0;
        for buy in &self.buying {
            let item = stock.iter().find(|item| item.id == buy.item);
            asks += shop_asks(total(item.ok_or(Refusal::NotStocked)?), rates);
        }
        let mut trial = carried.clone();
        let mut pays = 0;
        for &share in &self.selling {
            let item = trial.share_of(share).ok_or(Refusal::NotCarried)?;
            if item.holds_locked() {
                return Err(Refusal::Locked);
            }
            if !self.buys(&item) {
                return Err(Refusal::NotForSale);
            }
            pays += match item.deposit_back().filter(|_| self.bar) {
                Some(copper) => copper * FINE_PER_COPPER,
                None => shop_pays_for(&item, rates, shop),
            };
            let taken = trial.take_share(share, &mut || Id::NOBODY);
            taken.ok_or(Refusal::NotForSale)?;
        }
        Ok(Totals {
            asks,
            pays,
            due: due(asks, pays),
        })
    }
}

/// Whether a shop takes it: never coins (they pay), quest items (the
/// character's own), anything locked or The Way Inn's own (`item::OfInn`), or
/// anything holding any of these.
pub fn for_sale(item: &Item) -> bool {
    fn holds_coins(item: &Item) -> bool {
        item.kind.coin_value().is_some()
            || (item.contents.iter()).any(|placed| holds_coins(&placed.item))
            || item.above.iter().any(holds_coins)
    }
    !holds_coins(item) && !item.holds_quest_item() && !item.holds_locked() && !item.holds_inns()
}
