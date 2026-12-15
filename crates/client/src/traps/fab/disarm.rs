//! Disarm Trap in the menu of choices: on anything trappable with a known
//! trap in its cell (or a cell of it, as a click while choosing finds one),
//! greyed on a door or chest with none known, left out on plain ground with
//! none; out of reach unless within a cell of the player.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::trap::TrapAsk;

use super::super::disarm::{in_reach, nearest};
use super::super::known::KnownTraps;
use super::super::pending::{Asking, Pending};
use crate::character::CharacterSheet;
use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing,
    MapPosition, fab_slot,
};
use crate::inventory::Carried;
use crate::player::Player;

const DISARM: &str = "trap.disarm";

/// Offers Disarm Trap on something trappable.
pub(in crate::traps) fn offer_disarm(
    mut menu: ResMut<FabMenu>,
    (known, carried, sheet): (Res<KnownTraps>, Res<Carried>, Res<CharacterSheet>),
    player: Single<&MapPosition, With<Player>>,
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Trappable)) else {
        return;
    };
    let Some(cell) = target.cell else {
        return;
    };
    let trap = nearest(&known.0, cell, 0);
    let state = if trap.is_none() {
        if target.thing == FabThing::Ground {
            return;
        }
        FabState::Unable("No trap you know of here".to_owned())
    } else if !Ability::DisarmTrap.can_use(&carried.0, &sheet.0) {
        FabState::Unable("You can't disarm traps yet".to_owned())
    } else if in_reach(cell, (player.x, player.y)) {
        FabState::Ready
    } else {
        FabState::OutOfReach("Too far".to_owned())
    };
    let icon = FabIcon::Icon("lorc/mantrap");
    let item = FabItem::new(DISARM, icon, "Disarm Trap", fab_slot::DISARM);
    menu.offer(item.with_state(state));
}

/// Disarm Trap picked: asked beside it, walking there first.
pub(in crate::traps) fn disarm_chosen(
    mut chosen: MessageReader<FabChosen>,
    (known, dungeon): (Res<KnownTraps>, Res<CurrentDungeon>),
    player: Single<&MapPosition, With<Player>>,
    mut asking: Asking,
) {
    for chosen in chosen.read().filter(|c| c.key == DISARM) {
        let Some(cell) = chosen.target.cell else {
            continue;
        };
        let Some(trap) = nearest(&known.0, cell, 0) else {
            continue;
        };
        let standing = ((player.x, player.y), &dungeon.level, &*known);
        Pending::ask(&mut asking, TrapAsk::Disarm { trap }, cell, standing);
    }
}
