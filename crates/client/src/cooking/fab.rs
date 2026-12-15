//! Cook in the menu of choices (FAB menu plan PR 3): on a fire (a campfire
//! or fireplace, `Fire`), the Cooking panel opened facing it, so the kitchen
//! is found at that fire as the server finds it; greyed without the Cook
//! ability, out of reach unless beside it, which walks beside it first.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::spot::Spot;

use super::OpenCooking;
use super::bench::Bench;
use crate::character::CharacterSheet;
use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabPart, FabState,
    FabTarget, FaceTowards, MapPosition, fab_slot,
};
use crate::inventory::Carried;
use crate::player::{Arrived, Player, TakeStep, TravelTo, Walking};

const COOK: &str = "fire.cook";

/// The fire walked to, and the cell beside it walked to.
#[derive(Resource, Default)]
pub(super) struct CookAt(Option<((i64, i64), (i64, i64))>);

/// Whether `cell` is beside `at`, not under it.
fn beside(at: (i64, i64), cell: (i64, i64)) -> bool {
    at != cell && (cell.0 - at.0).abs().max((cell.1 - at.1).abs()) <= 1
}

/// The fire's cell nearest the player (a fireplace has several).
fn fire_cell(target: &FabTarget, at: (i64, i64)) -> Option<(i64, i64)> {
    match target.part {
        FabPart::Piece(piece) => {
            (piece.cells()).min_by_key(|&(x, y)| (x - at.0).pow(2) + (y - at.1).pow(2))
        }
        _ => target.cell,
    }
}

/// Offers Cook on a fire.
pub(super) fn offer_cook(
    mut menu: ResMut<FabMenu>,
    (carried, sheet): (Res<Carried>, Res<CharacterSheet>),
    player: Single<&MapPosition, With<Player>>,
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Fire)) else {
        return;
    };
    let at = (player.x, player.y);
    let state = if !Ability::Cook.can_use(&carried.0, &sheet.0) {
        FabState::Unable("You can't cook yet".to_owned())
    } else if fire_cell(target, at).is_some_and(|cell| beside(at, cell)) {
        FabState::Ready
    } else {
        FabState::OutOfReach("Too far".to_owned())
    };
    let icon = FabIcon::Icon("delapouite/cooking-pot");
    menu.offer(FabItem::new(COOK, icon, "Cook", fab_slot::COOK).with_state(state));
}

/// Turns to the fire and opens the panel (unless it is open already).
fn cook_at(
    fire: (i64, i64),
    bench: &Bench,
    (face, open): (
        &mut MessageWriter<FaceTowards>,
        &mut MessageWriter<OpenCooking>,
    ),
) {
    face.write(FaceTowards(Spot::middle_of(fire)));
    if bench.document.is_none() {
        open.write(OpenCooking);
    }
}

/// Cook picked: now beside the fire, else once walked beside it.
#[allow(clippy::too_many_arguments)]
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    (dungeon, bench): (Res<CurrentDungeon>, Res<Bench>),
    player: Single<&MapPosition, With<Player>>,
    mut cook: ResMut<CookAt>,
    mut travel: MessageWriter<TravelTo>,
    (mut face, mut open): (MessageWriter<FaceTowards>, MessageWriter<OpenCooking>),
) {
    for chosen in chosen.read().filter(|c| c.key == COOK) {
        let at = (player.x, player.y);
        let Some(fire) = fire_cell(&chosen.target, at) else {
            continue;
        };
        if beside(at, fire) {
            cook.0 = None;
            cook_at(fire, &bench, (&mut face, &mut open));
            continue;
        }
        let level = &dungeon.level;
        let near = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (fire.0 + dx, fire.1 + dy)));
        let to = near
            .filter(|&cell| cell != fire)
            .filter(|&(x, y)| level.is_walkable(x, y) && dungeon.remembered.is_seen(x, y))
            .min_by_key(|&(x, y)| (x - at.0).pow(2) + (y - at.1).pow(2));
        if let Some((x, y)) = to {
            cook.0 = Some((fire, (x, y)));
            travel.write(TravelTo { x, y });
        }
    }
}

/// Walking anywhere else, or a step of their own: not going to cook.
pub(super) fn change_of_mind(
    (mut steps, mut walking): (MessageReader<TakeStep>, MessageReader<Walking>),
    mut journeys: MessageReader<TravelTo>,
    mut cook: ResMut<CookAt>,
) {
    let stepped = steps.read().count() + walking.read().count() > 0;
    let to = cook.0.map(|(_, to)| to);
    let elsewhere = (journeys.read()).any(|journey| Some((journey.x, journey.y)) != to);
    if stepped || elsewhere {
        cook.0 = None;
    }
}

/// Arriving beside the fire opens the panel facing it.
pub(super) fn cook_on_arrival(
    mut arrivals: MessageReader<Arrived>,
    mut cook: ResMut<CookAt>,
    bench: Res<Bench>,
    (mut face, mut open): (MessageWriter<FaceTowards>, MessageWriter<OpenCooking>),
) {
    let Some(&Arrived { x, y }) = arrivals.read().last() else {
        return;
    };
    if let Some((fire, to)) = cook.0.take()
        && to == (x, y)
    {
        cook_at(fire, &bench, (&mut face, &mut open));
    }
}
