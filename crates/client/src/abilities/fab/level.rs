//! Abilities on things on the level in the menu of choices (FAB menu plan
//! PR 3): Search on anything trappable (Stop Searching while on), Fell Tree
//! on a tree, Collect Water on water, Feed on a fire (Make Campfire fed into
//! it) and Make Campfire on ground that can hold one. Greyed when the
//! ability can't be used (no axe, no empty bottle, no kindling), out of
//! reach unless beside the cell. Picked, done there (`at_cell.rs`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::campfire::can_hold_fire;

use super::super::icons::icon_path;
use super::super::peace::Peace;
use super::at_cell::{Doing, GoingTo, Job, beside, start};
use super::icon_name;
use crate::character::CharacterSheet;
use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabPart, FabState,
    FabTarget, FabThing, MapPosition, Searching, fab_slot,
};
use crate::inventory::Carried;
use crate::player::{Player, TravelTo};

/// Each ability offered here: its key, what it is on, its slot.
const OFFERS: [(&str, Ability, u16); 5] = [
    ("level.search", Ability::Search, fab_slot::SEARCH),
    ("level.fell", Ability::FellTree, fab_slot::FELL),
    (
        "level.water",
        Ability::CollectWater,
        fab_slot::COLLECT_WATER,
    ),
    ("level.feed", Ability::MakeCampfire, fab_slot::FEED),
    ("level.campfire", Ability::MakeCampfire, fab_slot::CAMPFIRE),
];

/// Whether the offer with `key` is for `target`.
fn suits(key: &str, target: &FabTarget, level: &shared::dungeon::Level) -> bool {
    match key {
        "level.search" => target.has(FabCategory::Trappable),
        "level.fell" => target.has(FabCategory::Tree),
        "level.water" => target.has(FabCategory::Water),
        "level.feed" => target.has(FabCategory::Fire),
        "level.campfire" => {
            let ground = target.thing == FabThing::Ground && target.has(FabCategory::Walkable);
            let fire = target.has(FabCategory::Fire);
            ground && !fire && target.cell.is_some_and(|(x, y)| can_hold_fire(level, x, y))
        }
        _ => false,
    }
}

/// What an offer is called.
fn label(key: &str, ability: Ability, searching: bool) -> &'static str {
    match key {
        "level.search" if searching => "Stop Searching",
        "level.feed" => "Feed",
        _ => ability.name(),
    }
}

/// The cell to do it at: a fireplace's cell nearest the player.
pub(super) fn cell_of(target: &FabTarget, player: (i64, i64)) -> Option<(i64, i64)> {
    match target.part {
        FabPart::Piece(piece) if target.has(FabCategory::Fire) => {
            (piece.cells()).min_by_key(|&(x, y)| (x - player.0).pow(2) + (y - player.1).pow(2))
        }
        _ => target.cell,
    }
}

/// Offers what suits the thing.
#[allow(clippy::too_many_arguments)]
pub(in crate::abilities) fn offer_level(
    mut menu: ResMut<FabMenu>,
    (carried, sheet, peace): (Res<Carried>, Res<CharacterSheet>, Res<Peace>),
    (dungeon, searching): (Res<CurrentDungeon>, Res<Searching>),
    player: Single<&MapPosition, With<Player>>,
) {
    let Some(target) = menu.target().cloned() else {
        return;
    };
    let at = (player.x, player.y);
    for (key, ability, slot) in OFFERS {
        if !suits(key, &target, &dungeon.level) {
            continue;
        }
        let near = cell_of(&target, at).is_some_and(|cell| beside(at, cell));
        let state = if !ability.can_use(&carried.0, &sheet.0) || peace.refuses(ability) {
            FabState::Unable("Can't do that now".to_owned())
        } else if near || key == "level.search" {
            FabState::Ready
        } else {
            FabState::OutOfReach("Too far".to_owned())
        };
        let icon = FabIcon::Icon(icon_name(icon_path(ability)));
        let item = FabItem::new(key, icon, label(key, ability, searching.0), slot);
        menu.offer(item.with_state(state));
    }
}

/// One of these picked: done at its cell. Search is pressed where the
/// player is when on already or within a cell, else beside the thing.
#[allow(clippy::too_many_arguments)]
pub(in crate::abilities) fn level_chosen(
    mut chosen: MessageReader<FabChosen>,
    (dungeon, searching): (Res<CurrentDungeon>, Res<Searching>),
    player: Single<&MapPosition, With<Player>>,
    mut going: ResMut<GoingTo>,
    mut travel: MessageWriter<TravelTo>,
    mut doing: Doing,
) {
    for chosen in chosen.read() {
        let Some(&(key, ability, _)) = OFFERS.iter().find(|(key, ..)| *key == chosen.key) else {
            continue;
        };
        if key == "level.search" && searching.0 {
            doing.0.press(ability);
            continue;
        }
        let Some(cell) = cell_of(&chosen.target, (player.x, player.y)) else {
            continue;
        };
        let near = (cell.0 - player.x).abs().max((cell.1 - player.y).abs()) <= 1;
        if key == "level.search" && near {
            doing.0.press(ability);
            continue;
        }
        let job = Job {
            cell,
            thing: ability.into(),
            aimed: None,
            extinguish: false,
        };
        let place = (&*dungeon, &**player);
        start(job, place, &mut going, &mut travel, &mut doing);
    }
}

#[cfg(test)]
mod tests;
