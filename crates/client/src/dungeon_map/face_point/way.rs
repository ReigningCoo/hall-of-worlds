//! Ways and plants in the menu of choices (FAB menu plan PR 3): Go up, Go
//! down or Go through on stairs, a Hall gate or a way into The Way Inn, and
//! Pick on a plant, patch or fruit tree. Picked, each goes the way a click
//! does: travelling to the stairs or gate uses them on arriving (`site`), a
//! way into the inn is stepped through from the tile in front
//! (`InnWayClicked`), and Pick asks for the plant to be picked on getting there
//! (`PickPlant`, `herbs/pick.rs`), beside a trunk if it has one.

use bevy::prelude::*;
use shared::fruit::Fruits;
use shared::fungus::Fungi;
use shared::vegetable::Vegetables;

use super::super::herbs::PickPlant;
use super::super::inn_way_click::InnWayClicked;
use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabPart, FabState,
    HerbTable, ServerClock, fab_slot,
};
use crate::player::TravelTo;

const GO: &str = "level.go";
const PICK: &str = "level.pick";

/// What going this way is called.
fn go_label(part: FabPart) -> &'static str {
    match part {
        FabPart::Stairs { up: true } => "Go up",
        FabPart::Stairs { up: false } => "Go down",
        _ => "Go through",
    }
}

/// Offers Go on a way.
pub(super) fn offer_go(mut menu: ResMut<FabMenu>) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Way)) else {
        return;
    };
    let icon = match target.part {
        FabPart::Stairs { .. } => "delapouite/stairs",
        _ => "delapouite/open-gate",
    };
    let label = go_label(target.part);
    menu.offer(FabItem::new(GO, FabIcon::Icon(icon), label, fab_slot::GO));
}

/// Whether what grows at `(x, y)` can be picked now, as `herbs/pick.rs`
/// asks.
fn ripe(dungeon: &CurrentDungeon, table: &HerbTable, now: u64, (x, y): (i64, i64)) -> bool {
    let level = &dungeon.level;
    let herb = (level.herb_at(x, y))
        .and_then(|patch| Some((patch, table.get(&patch.herb)?)))
        .is_some_and(|(patch, def)| patch.can_pick(def, now));
    let fruit = (level.fruit_at(x, y))
        .and_then(|plant| Some((plant, Fruits::built_in().get(&plant.fruit)?)))
        .is_some_and(|(plant, def)| plant.can_pick(def, now));
    let vegetable = (level.vegetable_at(x, y))
        .and_then(|plant| Some((plant, Vegetables::built_in().get(&plant.vegetable)?)))
        .is_some_and(|(plant, def)| plant.can_pick(def, now));
    let fungus = (level.fungus_at(x, y))
        .and_then(|patch| Some((patch, Fungi::built_in().get(&patch.fungus)?)))
        .is_some_and(|(patch, def)| patch.can_pick(def, now));
    herb || fruit || vegetable || fungus
}

/// Offers Pick on something growing, greyed until it is ready.
pub(super) fn offer_pick(
    mut menu: ResMut<FabMenu>,
    (dungeon, table, clock): (Res<CurrentDungeon>, Res<HerbTable>, Res<ServerClock>),
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Pickable)) else {
        return;
    };
    let Some(cell) = target.cell else {
        return;
    };
    let now = clock.minutes.max(0.0) as u64;
    let state = match ripe(&dungeon, &table, now, cell) {
        true => FabState::Ready,
        false => FabState::Unable("Not ready to pick".to_owned()),
    };
    let item = FabItem::new(PICK, FabIcon::Icon("lorc/grab"), "Pick", fab_slot::PICK);
    menu.offer(item.with_state(state));
}

/// Go or Pick picked: there, as a click goes.
pub(super) fn go_there(
    mut chosen: MessageReader<FabChosen>,
    mut travel: MessageWriter<TravelTo>,
    (mut inn_way, mut pick): (MessageWriter<InnWayClicked>, MessageWriter<PickPlant>),
) {
    for chosen in chosen.read() {
        if chosen.key != GO && chosen.key != PICK {
            continue;
        }
        let Some((x, y)) = chosen.target.cell else {
            continue;
        };
        if chosen.key == GO
            && let FabPart::InnWay(front) = chosen.target.part
        {
            inn_way.write(InnWayClicked {
                x: front.0,
                y: front.1,
            });
        }
        travel.write(TravelTo { x, y });
        if chosen.key == PICK {
            pick.write(PickPlant { x, y });
        }
    }
}

#[cfg(test)]
mod tests;
