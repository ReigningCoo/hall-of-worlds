//! Items in the menu of choices (FAB menu on items PR 1, owner 2026-12-17):
//! the copy of a carried item the menu opened on, and Quick move, which was
//! the right-click's: to the other side as `hold::quick_target` finds it,
//! greyed with why it can't go; while trading, into or out of the trade.

use bevy::prelude::*;

use super::hold::{QuickFrom, quick_target};
use super::hold_items::chest_open;
use super::panels::OpenGrids;
use super::{Carried, Holding, Stacks};
use crate::common::{
    Benches, FabCategory, FabChosen, FabIcon, FabItem, FabItemPlace, FabMenu, FabState, FabTarget,
    GameView, TakesGifts, Trading, fab_slot,
};

const KEY: &str = "item.quick";

/// Fills in the copy of a carried, worn or binned item the menu just opened
/// on (`FabSystems::Find`): its cells don't keep one.
pub(super) fn find_item(mut menu: ResMut<FabMenu>, carried: Res<Carried>) {
    let Some(target) = menu.fresh_item_mut() else {
        return;
    };
    let Some((place, copy @ None)) = target.item.as_mut() else {
        return;
    };
    if matches!(
        place,
        FabItemPlace::Carried | FabItemPlace::Worn | FabItemPlace::Bin
    ) {
        let id = target_id(&target.thing);
        *copy = id.and_then(|id| carried.0.find(id)).cloned().map(Box::new);
    }
}

/// The item's id, if the menu is about one.
fn target_id(thing: &crate::common::FabThing) -> Option<shared::id::Id> {
    match *thing {
        crate::common::FabThing::Item(id) => Some(id),
        _ => None,
    }
}

/// What a quick move of the item the menu is about would move, if it can
/// move that way at all.
fn quick_from(target: &FabTarget, trading: &Trading) -> Option<QuickFrom> {
    let id = target_id(&target.thing)?;
    match target.item_place()? {
        FabItemPlace::Carried | FabItemPlace::Worn | FabItemPlace::Bin => {
            Some(QuickFrom::Carried(id))
        }
        FabItemPlace::Ground => Some(QuickFrom::Ground(Box::new(target.item()?.clone()))),
        // Out of a chest, or any furniture holding things.
        FabItemPlace::Stock(with) if Benches::at_of(with).is_some() => {
            Some(QuickFrom::stock(with, target.item()?))
        }
        // Another grid's only moves in and out of a trade.
        FabItemPlace::Stock(with) if trading.with.is_some() => {
            Some(QuickFrom::Stock { with, item: id })
        }
        _ => None,
    }
}

/// Offers Quick move on items carried, on the ground, in a chest or in a trade.
#[allow(clippy::too_many_arguments)]
pub(super) fn offer_quick(
    mut menu: ResMut<FabMenu>,
    carried: Res<Carried>,
    (open, takes): (Res<OpenGrids>, Query<&TakesGifts>),
    view: Res<State<GameView>>,
    stacks: Res<Stacks>,
    trading: Res<Trading>,
    god: Res<crate::common::GodMode>,
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Item)) else {
        return;
    };
    let Some(from) = quick_from(target, &trading) else {
        return;
    };
    let in_grid = |id| !carried.0.in_bin(id) && carried.0.placed(id).is_some();
    let in_trade = trading.with.is_some()
        && match &from {
            QuickFrom::Carried(id) => in_grid(*id),
            QuickFrom::Stock { .. } => true,
            QuickFrom::Ground(_) | QuickFrom::Bench { .. } => false,
        };
    // A locked one is never put into a trade (companions' home plan PR 2).
    let locked = target.item().is_some_and(shared::item::Item::holds_locked);
    let state = match in_trade {
        true if locked && matches!(from, QuickFrom::Carried(_)) => {
            FabState::Unable("It is locked.".to_owned())
        }
        true => FabState::Ready,
        false => {
            // Only sites have ground.
            let has_ground = *view.get() == GameView::Dungeon;
            let mut bags = open.bags_open();
            bags.extend(chest_open(takes.iter()));
            match quick_target(&carried.0, &from, &bags, stacks.0, (has_ground, god.0)) {
                Some(Ok(_)) => FabState::Ready,
                Some(Err(why)) => FabState::Unable(why.words()),
                None => FabState::Unable("It has nowhere else to go.".to_owned()),
            }
        }
    };
    let icon = FabIcon::Icon("lorc/swap-bag");
    let item = FabItem::new(KEY, icon, "Quick move", fab_slot::QUICK_MOVE);
    menu.offer(item.with_state(state));
}

/// Picking Quick move does what the right-click did (`hold_items`' quick
/// move, or the trade's while trading).
pub(super) fn quick_chosen(
    mut chosen: MessageReader<FabChosen>,
    trading: Res<Trading>,
    mut holding: ResMut<Holding>,
) {
    for chosen in chosen.read().filter(|c| c.key == KEY) {
        if let Some(from) = quick_from(&chosen.target, &trading) {
            holding.quick = Some(from);
        }
    }
}
