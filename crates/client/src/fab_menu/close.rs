//! The menu closes by itself when what it is about goes: a creature dies or
//! leaves sight, a token goes, an item is no longer drawn where it was, the
//! level or the view changes, or nothing at all is offered for it.

use bevy::prelude::*;

use super::item::DrawnItems;
use super::pick::close;
use super::state::Using;
use super::things::Under;
use crate::common::{FabMenu, FabThing, GameView, Other};

/// Closes the menu when its target is gone (before this frame's items).
pub fn close_when_gone(
    view: Res<State<GameView>>,
    others: Query<&Other>,
    // Any entity: world map tokens have no `Transform` of their own.
    tokens: Query<()>,
    (under, items): (Under, DrawnItems),
    (mut menu, mut using): (ResMut<FabMenu>, ResMut<Using>),
) {
    let Some(target) = menu.target() else {
        return;
    };
    let gone = match target.thing {
        FabThing::Creature(id) => !others.iter().any(|other| other.id == id),
        FabThing::Token(token) => tokens.get(token).is_err(),
        FabThing::Item(id) => {
            let place = target.item_place();
            place.is_none_or(|place| !items.still_drawn(id, place))
        }
        _ => false,
    };
    if gone || view.is_changed() || under.level() != using.level {
        close(&mut menu, &mut using);
    }
}

/// With nothing offered once owners have answered, there is no menu.
pub fn close_when_empty(mut menu: ResMut<FabMenu>, mut using: ResMut<Using>) {
    if menu.open.as_ref().is_some_and(|open| !open.fresh) && menu.items.is_empty() {
        close(&mut menu, &mut using);
    }
}
