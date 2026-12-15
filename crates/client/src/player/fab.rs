//! Doors in walls in the menu of choices (FAB menu plan PR 3): Open on a
//! closed door, Close on an open one, greyed on a broken one, out of reach
//! unless beside it. Picked, it is asked as the O key asks (`door_key.rs`):
//! opening one out of reach travels to it, which opens it on coming to it
//! (`doors.rs`); closing one walks beside it first, then closes the doors
//! beside the player (the server leaves one with something in its doorway).

use bevy::prelude::*;
use shared::door::Swing;
use shared::dungeon::Level;
use shared::protocol::DoorAsk;

use super::doors::AskDoor;
use super::{Arrived, Player, TakeStep, TravelTo, Walking};
use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabSystems,
    MapPosition, fab_slot,
};

const DOOR: &str = "door.open_close";

pub(super) struct FabDoorPlugin;

impl Plugin for FabDoorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Closing>().add_systems(
            Update,
            (
                offer_door.in_set(FabSystems::Answer),
                (change_of_mind, take_chosen, close_on_arrival).chain(),
            ),
        );
    }
}

/// The door the player is walking beside to close, and the cell beside it.
#[derive(Resource, Default)]
struct Closing(Option<(i64, i64)>);

/// Whether `door` is beside `at` (or under it).
fn beside(at: (i64, i64), door: (i64, i64)) -> bool {
    (door.0 - at.0).abs().max((door.1 - at.1).abs()) <= 1
}

/// What a door can be asked now: `Some(true)` to open, `Some(false)` to
/// close, `None` if broken.
fn opens(level: &Level, (x, y): (i64, i64)) -> Option<bool> {
    match level.swing(x, y) {
        Some(Swing::Broken(_)) => None,
        _ => Some(level.is_shut(x, y)),
    }
}

/// Offers Open or Close on a door in a wall.
fn offer_door(
    mut menu: ResMut<FabMenu>,
    dungeon: Res<CurrentDungeon>,
    player: Single<&MapPosition, With<Player>>,
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Openable)) else {
        return;
    };
    let Some(cell) = target.cell else {
        return;
    };
    let near = beside((player.x, player.y), cell);
    let (label, state) = match opens(&dungeon.level, cell) {
        None => ("Close", FabState::Unable("It is broken".to_owned())),
        Some(open) => {
            let label = if open { "Open" } else { "Close" };
            match near {
                true => (label, FabState::Ready),
                false => (label, FabState::OutOfReach("Too far".to_owned())),
            }
        }
    };
    let icon = FabIcon::Icon("delapouite/door-handle");
    menu.offer(FabItem::new(DOOR, icon, label, fab_slot::DOOR).with_state(state));
}

/// The seen cell beside `door` that can be walked on, nearest `from`.
fn beside_door(dungeon: &CurrentDungeon, from: (i64, i64), door: (i64, i64)) -> Option<(i64, i64)> {
    let level = &dungeon.level;
    let near = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (door.0 + dx, door.1 + dy)));
    near.filter(|&cell| cell != door)
        .filter(|&(x, y)| level.is_walkable(x, y) && dungeon.remembered.is_seen(x, y))
        .min_by_key(|&(x, y)| (x - from.0).pow(2) + (y - from.1).pow(2))
}

/// Open or Close picked: asked now beside the door, else walked to.
fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    dungeon: Res<CurrentDungeon>,
    player: Single<&MapPosition, With<Player>>,
    mut closing: ResMut<Closing>,
    (mut asks, mut travel): (MessageWriter<AskDoor>, MessageWriter<TravelTo>),
) {
    for chosen in chosen.read().filter(|c| c.key == DOOR) {
        let Some(door) = chosen.target.cell else {
            continue;
        };
        let at = (player.x, player.y);
        match opens(&dungeon.level, door) {
            None => {}
            Some(true) if beside(at, door) => {
                asks.write(AskDoor(DoorAsk::Open {
                    x: door.0,
                    y: door.1,
                }));
            }
            // Coming to it opens it.
            Some(true) => {
                travel.write(TravelTo {
                    x: door.0,
                    y: door.1,
                });
            }
            Some(false) if beside(at, door) && at != door => {
                asks.write(AskDoor(DoorAsk::CloseNear));
            }
            Some(false) => {
                if let Some((x, y)) = beside_door(&dungeon, at, door) {
                    closing.0 = Some((x, y));
                    travel.write(TravelTo { x, y });
                }
            }
        }
    }
}

/// Walking anywhere else, or a step of their own: they aren't going to close it.
fn change_of_mind(
    (mut steps, mut walking): (MessageReader<TakeStep>, MessageReader<Walking>),
    mut journeys: MessageReader<TravelTo>,
    mut closing: ResMut<Closing>,
) {
    let stepped = steps.read().count() + walking.read().count() > 0;
    let elsewhere = (journeys.read()).any(|journey| Some((journey.x, journey.y)) != closing.0);
    if stepped || elsewhere {
        closing.0 = None;
    }
}

/// Arriving beside the door to close closes it.
fn close_on_arrival(
    mut arrivals: MessageReader<Arrived>,
    mut closing: ResMut<Closing>,
    mut asks: MessageWriter<AskDoor>,
) {
    let Some(&Arrived { x, y }) = arrivals.read().last() else {
        return;
    };
    if closing.0.take() == Some((x, y)) {
        asks.write(AskDoor(DoorAsk::CloseNear));
    }
}

#[cfg(test)]
mod tests;
