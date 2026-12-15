//! Putting a fire out by hand (`ClientMessage::Extinguish`, FAB menu plan PR
//! 4): the fireplace faced burning kindling, else the campfire faced. It
//! stops at once (`Campfire::extinguish`); a campfire's Ash and unburnt
//! kindling are left on the ground at its cell, a fireplace's kindling goes
//! back into its log basket (what doesn't fit dropped where the player
//! stands). An uncleared bandit camp's fire is the bandits' and stays lit.

use shared::campfire::campfire_faced;
use shared::creature::Size;
use shared::facing::Heading;
use shared::fireplace::fireplace_faced;
use shared::furniture::{Furniture, Held};
use shared::item::{Item, ItemKind};
use shared::spot::Spot;
use shared::woodcutting::new_kindling;

use super::camp::camp_keeps;
use super::{FireTarget, fire_now, keep_campfire, saved_campfire};
use crate::ServerWorld;
use crate::ids::new_id;
use crate::sites::{Visit, fireside, keep_held};

/// The fire someone on this visit facing `heading` would put out: a
/// fireplace burning kindling (`FireTarget::Fireplace`), else a campfire
/// (`FireTarget::Feed`); `None` if none is burning there.
pub(crate) fn out_target(
    world: &mut ServerWorld,
    visit: &Visit,
    heading: Heading,
) -> Option<FireTarget> {
    let now = fire_now(world);
    let fireplace = fireplace_faced(&visit.level.level, visit.spot(), heading)
        .and_then(|piece| visit.held_at(piece.at.0, piece.at.1));
    if let Some(here) = fireplace
        && let Furniture::Fireplace { fireplace } = here.piece.furniture
    {
        let side = fireside(world, here.key, fireplace);
        let burning = side.fire.as_ref().is_some_and(|fire| fire.is_lit(now));
        return (burning && !side.always_lit).then_some(FireTarget::Fireplace(here.piece.at));
    }
    let level = visit.cells();
    let burning = |x: i64, y: i64| level.campfire_at(x, y).is_some();
    let (x, y) = campfire_faced(level, visit.spot(), heading, burning)?;
    let key = visit.plant_key(x, y);
    let lit = saved_campfire(world, key).is_some_and(|fire| fire.is_lit(now));
    (lit && !camp_keeps(world, key)).then_some(FireTarget::Feed((x, y)))
}

/// Puts out the fire at `target`: the pieces of kindling left unburnt, or
/// `None` if it can't be now (gone out, or never a fire put out by hand).
pub(crate) fn put_out_fire(
    world: &mut ServerWorld,
    visit: &Visit,
    target: FireTarget,
) -> Option<u32> {
    let now = fire_now(world);
    match target {
        FireTarget::Feed(cell) => {
            let key = visit.plant_key(cell.0, cell.1);
            if camp_keeps(world, key) {
                return None;
            }
            let out = saved_campfire(world, key)?.extinguish(now)?;
            keep_campfire(world, key, None);
            let mut ash = Item::new(new_id(), ItemKind::Ash);
            ash.count = out.ash.max(1);
            let kindling =
                (out.kindling.iter()).map(|&(wood, n)| new_kindling(wood, n, new_id(), None));
            let left = out.kindling.iter().map(|&(_, n)| n).sum();
            drop_here(
                world,
                visit,
                Spot::middle_of(cell),
                std::iter::once(ash).chain(kindling),
            );
            Some(left)
        }
        FireTarget::Fireplace(at) => {
            let here = visit.held_at(at.0, at.1)?;
            let Furniture::Fireplace { fireplace } = here.piece.furniture else {
                return None;
            };
            let mut side = fireside(world, here.key, fireplace);
            let unburnt = side.fire.as_ref()?.extinguish(now)?;
            let left = unburnt.kindling.iter().map(|&(_, n)| n).sum();
            let over = side.extinguish(now, &mut new_id)?;
            keep_held(world, here.key, Held::Fire(side));
            drop_here(world, visit, visit.spot(), over);
            Some(left)
        }
        FireTarget::Light(_) | FireTarget::Hearth(_) => None,
    }
}

/// Drops `items` on the ground of the visit's level at `at` (into a bag
/// already in reach there, as anything dropped).
fn drop_here(
    world: &mut ServerWorld,
    visit: &Visit,
    at: Spot,
    items: impl IntoIterator<Item = Item>,
) {
    let items: Vec<Item> = items.into_iter().collect();
    if items.is_empty() {
        return;
    }
    let level = world
        .site_mut(visit.id)
        .levels
        .entry(visit.index)
        .or_default();
    crate::ground::drop_at(&mut level.ground, Size::Medium, at, items);
}
