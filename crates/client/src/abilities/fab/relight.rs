//! Relight in the menu of choices (endgame): on a World Gate standing dark in
//! the wilderness, by mouse or touch. Picked from further off, the player
//! walks beside it first (`at_cell.rs`); the server times it and says how it
//! goes (`ClientMessage::Relight`, `abilities/relight.rs`).

use bevy::prelude::*;
use shared::ability::Ability;

use super::at_cell::{AsItself, Doing, GoingTo, Job, start};
use crate::common::CurrentDungeon;
use crate::common::{
    DarkGateHere, FabChosen, FabIcon, FabItem, FabMenu, FabPart, MapPosition, OwnAbility, fab_slot,
};
use crate::player::{Player, TravelTo};

const KEY: &str = "level.relight";
const ICON: &str = "lorc/magic-gate";

/// Offers Relight on the gate standing dark here.
pub(in crate::abilities) fn offer_relight(
    mut menu: ResMut<FabMenu>,
    dark: DarkGateHere,
    player: Single<&MapPosition, With<Player>>,
) {
    let on_gate = |cell| cell == dark.cell(player.x);
    let gate = (menu.target())
        .filter(|target| target.part == FabPart::Gate)
        .is_some_and(|target| target.cell.is_some() && on_gate(target.cell));
    if gate {
        menu.offer(FabItem::new(
            KEY,
            FabIcon::Icon(ICON),
            "Relight",
            fab_slot::RELIGHT,
        ));
    }
}

/// Relight picked: done beside the gate, facing it.
pub(in crate::abilities) fn relight_chosen(
    mut chosen: MessageReader<FabChosen>,
    (dungeon, time, own): (Res<CurrentDungeon>, Res<Time>, Res<OwnAbility>),
    player: Single<&MapPosition, With<Player>>,
    mut going: ResMut<GoingTo>,
    mut travel: MessageWriter<TravelTo>,
    mut doing: Doing,
) {
    for chosen in chosen.read().filter(|chosen| chosen.key == KEY) {
        let Some(cell) = chosen.target.cell else {
            continue;
        };
        if own.is_winding_up(time.elapsed_secs_f64()) {
            continue;
        }
        let job = Job {
            cell,
            thing: Ability::MakeCampfire.into(),
            aimed: None,
            as_itself: Some(AsItself::Relight),
        };
        let place = (&*dungeon, &**player);
        start(job, place, &mut going, &mut travel, &mut doing);
    }
}
