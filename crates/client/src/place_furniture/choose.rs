//! Which furniture item is being put down: turned on and off by Place, the
//! first carried (then lying in reach) at first, the next on Next, and
//! another when the one chosen is put down or gone.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::Item;

use super::panel::{open_panel, stop};
use super::{Placing, TogglePlacing};
use crate::common::ClickMode;
use crate::dom::Dom;
use crate::inventory::{Carried, GroundInReach};

/// Every furniture item that could be put down: carried first, in grid
/// order, then lying in reach.
pub(super) fn candidates<'a>(carried: &'a Carried, ground: &'a GroundInReach) -> Vec<&'a Item> {
    let lying = ground.0.iter().filter(|item| item.furniture().is_some());
    carried
        .0
        .furniture_carried()
        .into_iter()
        .chain(lying)
        .collect()
}

/// The one after `item` among `candidates`, round to the first.
pub(super) fn next_after(candidates: &[&Item], item: Option<Id>) -> Option<Id> {
    let at = item.and_then(|id| candidates.iter().position(|it| it.id == id));
    let next = at.map_or(0, |at| (at + 1) % candidates.len().max(1));
    candidates.get(next).map(|item| item.id)
}

/// Place turns placing on with the first piece, or off.
pub(super) fn toggle(
    mut toggled: MessageReader<TogglePlacing>,
    mut placing: ResMut<Placing>,
    mut mode: ResMut<ClickMode>,
    (carried, ground): (Res<Carried>, Res<GroundInReach>),
    mut dom: Dom,
    mut commands: Commands,
) {
    for TogglePlacing in toggled.read() {
        if *mode == ClickMode::PlaceOwn {
            stop(&mut placing, &mut mode, &mut commands);
            continue;
        }
        placing.item = next_after(&candidates(&carried, &ground), None);
        *mode = ClickMode::PlaceOwn;
        open_panel(&mut placing, &mut dom, &mut commands);
    }
}

/// While placing, the piece chosen stays one there is: another (or none)
/// once it is put down, dropped or gone.
pub(super) fn keep_item(
    mut placing: ResMut<Placing>,
    mode: Res<ClickMode>,
    (carried, ground): (Res<Carried>, Res<GroundInReach>),
) {
    if *mode != ClickMode::PlaceOwn {
        return;
    }
    let candidates = candidates(&carried, &ground);
    let there = placing
        .item
        .is_some_and(|id| candidates.iter().any(|item| item.id == id));
    if !there {
        let first = next_after(&candidates, None);
        if placing.item != first {
            placing.item = first;
        }
    }
}
