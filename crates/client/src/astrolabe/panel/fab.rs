//! Use on the Astrolabe in the menu of choices, as a click on it does.

use bevy::prelude::*;

use crate::common::{
    Astrolabe, CurrentDungeon, FabChosen, FabIcon, FabItem, FabMenu, FabPart, FabState,
    SpotPosition, UseAstrolabe, fab_slot,
};
use crate::player::Player;

const USE: &str = "astrolabe.use";

pub(super) fn offer_astrolabe(
    mut menu: ResMut<FabMenu>,
    dungeon: Res<CurrentDungeon>,
    player: Single<&SpotPosition, With<Player>>,
) {
    let on_it = |menu: &FabMenu| (menu.target()).is_some_and(|on| on.part == FabPart::Astrolabe);
    if !on_it(&menu) {
        return;
    }
    let state = match Astrolabe::in_reach(&dungeon, player.0) {
        true => FabState::Ready,
        false => FabState::OutOfReach("Too far".to_owned()),
    };
    let item = FabItem::new(USE, FabIcon::Icon("lorc/tinker"), "Use", fab_slot::USE);
    menu.offer(item.with_state(state));
}

pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    mut asked: MessageWriter<UseAstrolabe>,
) {
    if chosen.read().any(|chosen| chosen.key == USE) {
        asked.write(UseAstrolabe);
    }
}
