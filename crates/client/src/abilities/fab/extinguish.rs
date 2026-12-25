//! Extinguish in the menu of choices (FAB menu plan PR 4): on a campfire
//! burning, or a fireplace lit by kindling (not one a household keeps lit
//! for good), out of reach unless beside it. Picked, done beside it facing
//! it as Feed is (`at_cell.rs`); the server puts it out
//! (`ClientMessage::Extinguish`), leaving its unburnt kindling.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::furniture::Held;

use super::at_cell::{AsItself, Doing, GoingTo, Job, beside, start};
use super::level::cell_of;
use crate::common::{
    Benches, CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabPart, FabState,
    FabTarget, MapPosition, fab_slot,
};
use crate::player::{Player, TravelTo};

const KEY: &str = "level.extinguish";
const ICON: &str = "delapouite/empty-wood-bucket-handle";

/// Whether the fire in `target` burns and can be put out by hand: a
/// campfire on its cell, or a fireplace told lit and not lit for good.
fn burning(target: &FabTarget, level: &shared::dungeon::Level, benches: &Benches) -> bool {
    if !target.has(FabCategory::Fire) {
        return false;
    }
    match target.part {
        FabPart::Piece(piece) => {
            let for_good =
                matches!(benches.0.get(&piece.at), Some(Held::Fire(side)) if side.always_lit);
            benches.1.contains(&piece.at) && !for_good
        }
        _ => target
            .cell
            .is_some_and(|(x, y)| level.campfire_at(x, y).is_some()),
    }
}

/// Offers Extinguish on a fire burning.
pub(in crate::abilities) fn offer_extinguish(
    mut menu: ResMut<FabMenu>,
    (dungeon, benches): (Res<CurrentDungeon>, Res<Benches>),
    player: Single<&MapPosition, With<Player>>,
) {
    let Some(target) = menu.target().cloned() else {
        return;
    };
    if !burning(&target, &dungeon.level, &benches) {
        return;
    }
    let at = (player.x, player.y);
    let near = cell_of(&target, at).is_some_and(|cell| beside(at, cell));
    let state = match near {
        true => FabState::Ready,
        false => FabState::OutOfReach("Too far".to_owned()),
    };
    let item = FabItem::new(KEY, FabIcon::Icon(ICON), "Extinguish", fab_slot::EXTINGUISH);
    menu.offer(item.with_state(state));
}

/// Extinguish picked: done beside the fire, facing it.
pub(in crate::abilities) fn extinguish_chosen(
    mut chosen: MessageReader<FabChosen>,
    dungeon: Res<CurrentDungeon>,
    player: Single<&MapPosition, With<Player>>,
    mut going: ResMut<GoingTo>,
    mut travel: MessageWriter<TravelTo>,
    mut doing: Doing,
) {
    for chosen in chosen.read().filter(|chosen| chosen.key == KEY) {
        let Some(cell) = cell_of(&chosen.target, (player.x, player.y)) else {
            continue;
        };
        let job = Job {
            cell,
            thing: Ability::MakeCampfire.into(),
            aimed: None,
            as_itself: Some(AsItself::Extinguish),
        };
        let place = (&*dungeon, &**player);
        start(job, place, &mut going, &mut travel, &mut doing);
    }
}

#[cfg(test)]
mod tests;
