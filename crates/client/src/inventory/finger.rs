//! Picking things up with a finger: a press held on an item, then moved.

use bevy::prelude::*;
use shared::wear::Remover;

use super::hold::Held;
use super::panels::ItemCell;
use super::{Carried, Hand, Holding};
use crate::common::{FabMenu, GodMode, StockCell, TouchGesture, in_interface};
use crate::dom::{Finder, HeldObject};

/// The item cell in front of everything else, if one is: the nearest to
/// what is in front (`chain`: `dom::Hit`'s, or `dom::Finder`'s for a finger).
pub(super) fn item_cell_in_front(chain: &[Entity], cells: &Query<&ItemCell>) -> Option<ItemCell> {
    chain
        .iter()
        .find_map(|&entity| cells.get(entity).ok().copied())
}

/// How long a finger stays still on an item, once `TouchGesture::still_at`
/// says it is still, before it is the menu of choices' (`fab_menu`'s
/// `LONG_PRESS`) rather than a pick-up.
const MENU_PRESS: f32 = 0.5;

/// A finger still on an item: where it landed and since when it has been
/// still, waiting to see whether it moves (picking it up) or stays (the menu).
#[derive(Default)]
pub(super) struct Waiting(Option<(Vec2, f32)>);

/// A finger staying still on an item and then moving picks it up from where
/// it landed (owner, 2026-12-17); staying still `MENU_PRESS` longer leaves it
/// to the menu of choices. A tap shows its name, or opens it, and a finger
/// sliding straight away is scrolling.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn pick_up_by_finger(
    mut gesture: ResMut<TouchGesture>,
    (finder, cells, stock): (Finder, Query<&ItemCell>, Query<&StockCell>),
    (mut holding, mut object): (ResMut<Holding>, ResMut<HeldObject>),
    carried: Res<Carried>,
    god: Res<GodMode>,
    (ui_scale, time, menu): (Res<UiScale>, Res<Time<Real>>, Res<FabMenu>),
    (mut decided, mut waiting): (Local<Option<Vec2>>, Local<Waiting>),
    mut split: ResMut<super::split::Split>,
) {
    let now = time.elapsed_secs();
    if gesture.first_finger.is_none() {
        *decided = None;
        waiting.0 = None;
    }
    if let Some((start, since)) = waiting.0 {
        if menu.is_open() || object.thing().is_some() || now - since >= MENU_PRESS {
            // The menu's, or something else took it.
            waiting.0 = None;
        } else if gesture.still_at.is_none() && gesture.first_finger.is_some() {
            // It moved: picked up from where it landed.
            waiting.0 = None;
            pick_up_at(
                start,
                &finder,
                (&cells, &stock),
                (&mut holding, &mut object),
                &carried,
                god.0,
                &mut split,
            );
        }
    }
    if object
        .thing()
        .is_some_and(|thing| thing.item().is_some() && thing.by == Hand::Finger)
    {
        // Moving what it holds, not scrolling what is under it.
        gesture.drag = Vec2::ZERO;
    }
    let Some(start) = gesture
        .still_at
        .map(|start| in_interface(start, &ui_scale))
        .filter(|&start| object.thing().is_none() && *decided != Some(start))
    else {
        return;
    };
    *decided = Some(start);
    let chain = finder.chain_at(start);
    let on_item = item_cell_in_front(&chain, &cells).is_some()
        || chain.iter().any(|&entity| stock.contains(entity));
    if on_item {
        waiting.0 = Some((start, now));
    }
}

/// Picks up the item at `start` (interface pixels) by a finger.
#[allow(clippy::type_complexity)]
fn pick_up_at(
    start: Vec2,
    finder: &Finder,
    (cells, stock): (&Query<&ItemCell>, &Query<&StockCell>),
    (holding, object): (&mut ResMut<Holding>, &mut ResMut<HeldObject>),
    carried: &Carried,
    god: bool,
    split: &mut ResMut<super::split::Split>,
) {
    let chain = finder.chain_at(start);
    if let Some(cell) = item_cell_in_front(&chain, cells)
        && (god || carried.0.may_remove(cell.id, Remover::Wearer))
    {
        // A mixed stack is chosen from first: see `split`.
        if let Some(stack) = carried.0.find(cell.id).filter(|item| !item.is_even())
            && !carried.0.in_bin(cell.id)
        {
            split.0 = Some(super::split::Splitting::open(cell.id, stack.count(), start));
            return;
        }
        // A full sheath hung at the belt gives up its weapon, to draw.
        let cell = super::bag_slots::drawn_from(&carried.0, cell);
        if let Some(item) = carried.0.find(cell.id) {
            let held = Held {
                id: cell.id,
                rotation: cell.rotation,
                grip: cell.grip,
            };
            holding.pick_up(object, item, held, Hand::Finger, None);
        }
        return;
    }
    let stock = chain.iter().find_map(|&entity| stock.get(entity).ok());
    // (Not what is already in the trade, its copy in the Buying box.)
    if let Some(cell) = stock.filter(|cell| !cell.stays) {
        let held = Held {
            id: cell.item.id,
            rotation: cell.rotation,
            grip: cell.grip,
        };
        holding.pick_up(object, &cell.item, held, Hand::Finger, None);
        holding.stock = Some((cell.with, cell.item.clone()));
    }
}
