//! Trades between two characters, players or a player and an NPC (trading
//! plan PR 5): each side up to `SIDE_CELLS` × `SIDE_CELLS`, what is offered
//! staying carried until both are locked in, any change to either side
//! unlocking both. Each side is kept by its own character (the server's client), so the
//! state either is told is both sides put together (`Between`).

use serde::{Deserialize, Serialize};

use super::{Refusal, Share};
use crate::id::Id;
use crate::item::{Inventory, Item, Rotation};

/// How many cells wide and high each side of a trade is.
pub const SIDE_CELLS: u8 = 8;

/// Something carried put on one's side of a trade, where it lies there: a
/// share of it (`Share`), `count` of a counted stack and 1 for anything
/// else. The Buying box's things are offers too, always 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub item: Id,
    #[serde(default = "one")]
    pub count: u32,
    pub x: u8,
    pub y: u8,
    pub rotation: Rotation,
}

fn one() -> u32 {
    1
}

impl Offer {
    /// The share of what is carried it puts in the trade.
    pub fn share(&self) -> Share {
        Share {
            item: self.item,
            count: self.count,
        }
    }
}

/// One side of a trade: what its character offers, and whether they are
/// locked in (the Trade toggle).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Side {
    pub offers: Vec<Offer>,
    pub locked: bool,
}

/// A trade between two as one side is told it: their own side and the
/// other's (whose items come in `TradeStock`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Between {
    /// Who the trade is with: a player's character or an NPC.
    pub with: Id,
    pub mine: Side,
    pub theirs: Side,
    /// Which version of the trade this is: it moves on whenever anything on
    /// either side changes, and locking in names it (`TradeAsk::Lock`).
    #[serde(default)]
    pub version: u32,
    /// With one's own hireling (companions' home plan PR 3): its side is
    /// what is asked of it, and `TradeStock` all it holds, carried or worn,
    /// to ask for as a shop's stock is bought.
    #[serde(default)]
    pub hireling: bool,
}

impl Side {
    /// Whether `item` is offered.
    pub fn has(&self, item: Id) -> bool {
        self.offers.iter().any(|offer| offer.item == item)
    }

    /// `offer` put on this side (moved, if it is there already), checked
    /// against what is `carried`: it must be carried, tradeable, and fit in
    /// the side beside the rest. Unlocks the side.
    pub fn offer(&mut self, offer: Offer, carried: &Inventory) -> Result<(), Refusal> {
        let item = carried.share_of(offer.share()).ok_or(Refusal::NotCarried)?;
        if item.holds_locked() {
            return Err(Refusal::Locked);
        }
        if !for_trade(&item) {
            return Err(Refusal::NotForSale);
        }
        self.place(offer, &item, carried)
    }

    /// `offer` of something one's own hireling `held` (carried or worn) put
    /// on its side, as `offer` does, except that what its owner locked on
    /// it may be asked for (companions' home plan PR 3). Unlocks the side.
    pub fn ask(&mut self, offer: Offer, held: &Inventory) -> Result<(), Refusal> {
        let item = held.share_of(offer.share()).ok_or(Refusal::NotStocked)?;
        if item.holds_quest_item() {
            return Err(Refusal::NotForSale);
        }
        self.place(offer, &item, held)
    }

    /// `offer` of `item` (its share of `carried`) put on this side if it
    /// fits beside the rest, not inside something else on it.
    fn place(&mut self, offer: Offer, item: &Item, carried: &Inventory) -> Result<(), Refusal> {
        // Inside something else offered: it goes with that already.
        let within = |other: &Offer| {
            other.item != offer.item
                && carried
                    .share_of(other.share())
                    .is_some_and(|outer| holds(&outer, offer.item) || holds(item, other.item))
        };
        if self.offers.iter().any(within) {
            return Err(Refusal::AlreadyIn);
        }
        let mut taken = [[false; SIDE_CELLS as usize]; SIDE_CELLS as usize];
        for other in self.offers.iter().filter(|other| other.item != offer.item) {
            let other_item = carried.share_of(other.share()).ok_or(Refusal::NotCarried)?;
            let shape = other_item.shape();
            for (x, y) in cells(shape.turned(other.rotation), other.x, other.y) {
                taken[y as usize][x as usize] = true;
            }
        }
        let shape = item.shape().turned(offer.rotation);
        let fits = (offer.x as u32 + shape.width as u32 <= SIDE_CELLS as u32)
            && (offer.y as u32 + shape.height as u32 <= SIDE_CELLS as u32)
            && cells(shape, offer.x, offer.y).all(|(x, y)| !taken[y as usize][x as usize]);
        if !fits {
            return Err(Refusal::NoRoom);
        }
        self.offers.retain(|other| other.item != offer.item);
        self.offers.push(offer);
        self.locked = false;
        Ok(())
    }

    /// Where `item`, carried, would go on this side put in the first free
    /// place (along each row from the top left, turned a quarter if it fits
    /// only so), as a right-click puts it: `None` if it can't go at all.
    pub fn first_free(&self, share: Share, carried: &Inventory) -> Option<Offer> {
        self.first_free_by(share, carried, Self::offer)
    }

    /// Where something one's own hireling `held` would go on its side put in
    /// the first free place, as `first_free` (companions' home plan PR 3).
    pub fn first_free_asked(&self, share: Share, held: &Inventory) -> Option<Offer> {
        self.first_free_by(share, held, Self::ask)
    }

    /// The first place `put` takes `share` of `carried` on this side.
    fn first_free_by(
        &self,
        share: Share,
        carried: &Inventory,
        put: impl Fn(&mut Self, Offer, &Inventory) -> Result<(), Refusal>,
    ) -> Option<Offer> {
        carried.share_of(share)?;
        let places = (0..SIDE_CELLS).flat_map(|y| (0..SIDE_CELLS).map(move |x| (x, y)));
        let places: Vec<(u8, u8)> = places.collect();
        [Rotation::None, Rotation::None.next()]
            .into_iter()
            .find_map(|rotation| {
                places.iter().find_map(|&(x, y)| {
                    let offer = Offer {
                        item: share.item,
                        count: share.count,
                        x,
                        y,
                        rotation,
                    };
                    put(&mut self.clone(), offer, carried).ok().map(|()| offer)
                })
            })
    }

    /// Takes off whatever now lies inside something else on this side (moved
    /// there since, of what is `carried`): it goes with that already.
    /// Whether anything did, which unlocks the side.
    pub fn drop_inside(&mut self, carried: &Inventory) -> bool {
        let outers: Vec<Item> = (self.offers.iter())
            .filter_map(|offer| carried.share_of(offer.share()))
            .collect();
        let before = self.offers.len();
        self.offers
            .retain(|offer| !outers.iter().any(|outer| holds(outer, offer.item)));
        let dropped = self.offers.len() < before;
        self.locked &= !dropped;
        dropped
    }

    /// `item` taken back off this side, unlocking it if it was there.
    pub fn take_back(&mut self, item: Id) {
        if self.has(item) {
            self.offers.retain(|offer| offer.item != item);
            self.locked = false;
        }
    }

    /// Whether everything offered is still carried and tradeable: what
    /// settling checks first.
    pub fn still_carried(&self, carried: &Inventory) -> bool {
        (self.offers.iter())
            .all(|offer| (carried.share_of(offer.share())).is_some_and(|item| for_trade(&item)))
    }

    /// Whether everything asked of one's own hireling is still `held` by it
    /// (companions' home plan PR 3).
    pub fn still_held(&self, held: &Inventory) -> bool {
        (self.offers.iter()).all(|offer| {
            (held.share_of(offer.share())).is_some_and(|item| !item.holds_quest_item())
        })
    }

    /// What is offered, taken out of `carried` (with all in it), in order:
    /// `None`, and `carried` as it was, if anything has gone.
    pub fn hand_over(
        &self,
        carried: &mut Inventory,
        new_id: &mut impl FnMut() -> Id,
    ) -> Option<Vec<Item>> {
        let mut trial = carried.clone();
        let items = (self.offers.iter()).map(|offer| trial.take_share(offer.share(), new_id));
        let items = items.collect::<Option<Vec<Item>>>()?;
        *carried = trial;
        Some(items)
    }
}

/// Whether something can be traded to another character: anything but a
/// quest item or something holding one (quest items are the character's
/// own) or The Way Inn's own things (`item::OfInn`). Coins can, unlike to a shop.
pub fn for_trade(item: &Item) -> bool {
    !item.holds_quest_item() && !item.holds_locked() && !item.holds_inns()
}

/// Whether `outer` has `id` inside it, at any depth, also stacked on
/// something there.
fn holds(outer: &Item, id: Id) -> bool {
    (outer.contents.iter())
        .flat_map(|placed| placed.item.members())
        .any(|one| one.id == id || holds(one, id))
}

/// The side's cells a shape as it lies takes up, from (`left`, `top`).
fn cells(shape: crate::item::Shape, left: u8, top: u8) -> impl Iterator<Item = (u8, u8)> {
    let inside = move |&(x, y): &(u8, u8)| x < SIDE_CELLS && y < SIDE_CELLS;
    (shape.cells().map(move |(x, y)| (left + x, top + y))).filter(inside)
}
