//! Moving one of the player's own hireling's things on its Character panel
//! (companions' home plan PR 8, `common::companions::TheirGear`): from what
//! is carried, or a chest's or wardrobe's grid in the player's own room, to
//! what it wears or its pack, back, or between those two, each asked of the
//! server as `CompanionAsk::Move`. Only whole things move, and only while
//! the panel says they may be changed; the server checks it all again
//! (room, morale, room for it), a refusal told as a notice and every grid
//! put right by what it then tells.

use bevy::prelude::*;
use shared::companion::{CompanionAsk, GearPlace, GridSpot};
use shared::id::Id;
use shared::protocol::ClientMessage;

use super::super::hold::Target;
use super::super::{Carried, HeldBy, Holding};
use super::Outbox;
use crate::common::companions::TheirGear;
use crate::common::{Benches, GaveItem, HeldOverGifts, HeldStock, TookItem};
use crate::connection::ToServer;

/// Where a grid's id is, as a `GearPlace`, if it is the companion's or a
/// chest's.
fn place_of(id: Id) -> Option<GearPlace> {
    TheirGear::place_of(id).or_else(|| Benches::at_of(id).map(|(at, _)| GearPlace::Chest(at)))
}

/// Whether something held from `from` (a grid's stock, or `None` when
/// carried) may be let go of on the grid `to`, where either is the open
/// companion's: `None` when neither is.
pub(super) fn may_go(their: &TheirGear, from: Option<Id>, to: Id) -> Option<bool> {
    let from_theirs = from.and_then(TheirGear::place_of);
    let to_theirs = TheirGear::place_of(to);
    if from_theirs.is_none() && to_theirs.is_none() {
        return None;
    }
    let changing = their.changing().is_some();
    Some(match (from.map(place_of), to_theirs) {
        // Moved about in its own grid.
        _ if from == Some(to) => true,
        // Carried, or from a chest, onto it.
        (None | Some(Some(GearPlace::Chest(_))), Some(_)) => changing,
        // From it to its other grid, or a chest.
        (Some(Some(_)), _) => changing && place_of(to).is_some(),
        _ => false,
    })
}

/// Lets go of what is held, if it is to or from the open companion's grids:
/// whether it was (nothing else is then done with it).
pub(super) fn let_go_theirs(
    held: HeldBy,
    aim: Target,
    holding: &mut ResMut<Holding>,
    carried: &mut ResMut<Carried>,
    (over_gifts, held_stock): (&HeldOverGifts, &mut ResMut<HeldStock>),
    out: &mut Outbox,
) -> bool {
    let gift = over_gifts.0;
    let from = holding.stock.as_ref().map(|(with, _)| *with);
    let to_theirs = gift.and_then(|gift| TheirGear::place_of(gift.to));
    let from_theirs = from.and_then(TheirGear::place_of);
    if from_theirs.is_none() && to_theirs.is_none() {
        return false;
    }
    let Some(who) = out.their.changing() else {
        // Only to look at: it snaps back.
        drop_stock(holding, held_stock);
        return true;
    };
    let item = held.item.id;
    let moved = match (from, gift) {
        // About in the same grid: only where it shows changes.
        (Some(from), Some(gift)) if gift.to == from => {
            out.gave.write(GaveItem(gift));
            None
        }
        (Some(from), Some(gift)) => place_of(from).zip(place_of(gift.to)),
        (Some(from), None) => into_carried(held, aim, holding, carried, from),
        (None, Some(_)) => to_theirs.and_then(|to| from_carried(holding, carried, item, to)),
        (None, None) => None,
    };
    if let Some((from_place, to_place)) = moved {
        let ask = CompanionAsk::Move {
            who,
            item,
            from: from_place,
            to: to_place,
        };
        out.to_server.write(ToServer(ClientMessage::Companion(ask)));
        if let Some(with) = from {
            out.took.write(TookItem { with, item });
        }
        if let Some(gift) = gift.filter(|gift| Some(gift.to) != from) {
            out.gave.write(GaveItem(gift));
        }
    }
    drop_stock(holding, held_stock);
    true
}

/// What is held from a grid is let go of.
fn drop_stock(holding: &mut ResMut<Holding>, held_stock: &mut ResMut<HeldStock>) {
    holding.stock = None;
    holding.group = None;
    holding.counted = None;
    held_stock.set_if_neq(HeldStock(None));
}

/// Something of theirs let go of over what is carried: put there at once,
/// where the server will put it if it can.
fn into_carried(
    held: HeldBy,
    aim: Target,
    holding: &Holding,
    carried: &mut Carried,
    from: Id,
) -> Option<(GearPlace, GearPlace)> {
    let from_place = TheirGear::place_of(from)?;
    let (_, item) = holding.stock.as_ref()?;
    let (holder, x, y, rotation) = super::super::hold::drop_move(&carried.0, held.item, aim)?;
    carried.0.add(item.clone(), holder, x, y, rotation).ok()?;
    let spot = GridSpot {
        holder,
        x,
        y,
        rotation,
    };
    Some((from_place, GearPlace::Carried(Some(spot))))
}

/// Something carried let go of on their grid: whole, and handed over at
/// once.
fn from_carried(
    holding: &mut Holding,
    carried: &mut Carried,
    item: Id,
    to: GearPlace,
) -> Option<(GearPlace, GearPlace)> {
    let whole = holding.group.take().is_none() & holding.counted.take().is_none();
    if !whole || carried.0.find(item).is_some_and(|it| it.holds_quest_item()) {
        return None;
    }
    carried.0.hand_over(item)?;
    Some((GearPlace::Carried(None), to))
}
