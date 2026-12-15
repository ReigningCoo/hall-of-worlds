//! Bags on the ground in the menu of choices (FAB menu plan PR 3): a bag
//! (cask, logs) is a `Container` with Open, out of reach unless the player
//! can reach it. Picked, it opens the Character panel on it as a click does,
//! walking to its cell first when too far (`clicks.rs`).

use bevy::prelude::*;
use shared::ground::in_reach;

use super::Heading;
use crate::common::{
    FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing, PlayerSize,
    SpotPosition, fab_slot,
};
use crate::inventory::OpenCharacter;
use crate::player::{Player, TravelTo};

const OPEN: &str = "bag.open";

/// A menu just opened: every bag at the point holds things.
pub(super) fn find_bags(mut menu: ResMut<FabMenu>) {
    let Some(open) = menu.fresh_mut() else {
        return;
    };
    for thing in &mut open.things {
        if matches!(thing.thing, FabThing::Bag(_)) {
            thing.categories.add(FabCategory::Container);
        }
    }
}

/// Offers Open on a bag.
pub(super) fn offer_open(
    mut menu: ResMut<FabMenu>,
    (player, size): (Single<&SpotPosition, With<Player>>, Res<PlayerSize>),
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Container)) else {
        return;
    };
    let FabThing::Bag(at) = target.thing else {
        return;
    };
    let state = match in_reach(size.0, player.0, at) {
        true => FabState::Ready,
        false => FabState::OutOfReach("Too far".to_owned()),
    };
    let icon = FabIcon::Icon("lorc/swap-bag");
    menu.offer(FabItem::new(OPEN, icon, "Open", fab_slot::OPEN).with_state(state));
}

/// Open picked: the Character panel now in reach, else on arriving.
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    (player, size): (Single<&SpotPosition, With<Player>>, Res<PlayerSize>),
    mut heading: ResMut<Heading>,
    (mut travel, mut open): (MessageWriter<TravelTo>, MessageWriter<OpenCharacter>),
) {
    for chosen in chosen.read().filter(|c| c.key == OPEN) {
        let FabThing::Bag(at) = chosen.target.thing else {
            continue;
        };
        if in_reach(size.0, player.0, at) {
            heading.0 = None;
            open.write(OpenCharacter);
        } else {
            let (x, y) = at.cell();
            travel.write(TravelTo { x, y });
            heading.0 = Some(at);
        }
    }
}
