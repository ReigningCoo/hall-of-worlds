//! Mark ▸ in the menu of choices: on walkable ground, a submenu of the ten
//! mark icons placing one on that cell in the colour last chosen. Marks are
//! only in the wilderness (owner), so elsewhere on a level it is grey; on the
//! world map's land, pois and World Gates it places one in the middle of the
//! point. Remove Mark on one of the player's own marks there.

use bevy::prelude::*;
use shared::map_mark::{MarkIcon, may_add_by_hand, middle_of_point};
use shared::protocol::{ClientMessage, MarkAsk};

use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabPart, FabState,
    FabTarget, MapMarks, Preferences, Wording, fab_slot,
};
use crate::connection::ToServer;

const GROUP: &str = "mark";
const ICON: &str = "mark.icon.";
const REMOVE: &str = "mark.remove";

/// Whether the target is on the world map (its cell a world map point).
fn on_world_map(target: &FabTarget) -> bool {
    target.has(FabCategory::Land) || target.has(FabCategory::Portal)
}

/// An icon's name: "Flag".
fn label(icon: MarkIcon) -> String {
    let key = icon.key();
    let mut letters = key.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// Offers Mark ▸ on walkable ground and on the world map: grey on a level
/// outside the wilderness, or at the most marks by hand.
pub(super) fn offer_mark(
    mut menu: ResMut<FabMenu>,
    dungeon: Res<CurrentDungeon>,
    marks: Res<MapMarks>,
    wording: Res<Wording>,
) {
    let Some(target) = menu.target() else {
        return;
    };
    let world_map = on_world_map(target);
    if !world_map && !target.has(FabCategory::Walkable) {
        return;
    }
    let state = if !world_map && !dungeon.is_wilderness() {
        FabState::Unable("Only in the wilderness".to_owned())
    } else if !may_add_by_hand(&marks.0) {
        FabState::Unable(super::words::too_many(&wording))
    } else {
        FabState::Ready
    };
    let ready = state == FabState::Ready;
    let flag = FabIcon::Icon("delapouite/flag-objective");
    menu.offer(FabItem::new(GROUP, flag, "Mark", fab_slot::MARK).with_state(state));
    if !ready {
        return;
    }
    for (index, icon) in MarkIcon::ALL.into_iter().enumerate() {
        let key = format!("{ICON}{}", icon.key());
        let picture = FabIcon::Picture(format!("{ICON}{}", icon.key()));
        let item = FabItem::new(key, picture, label(icon), index as u16);
        menu.offer(item.in_group(GROUP));
    }
}

/// Remove Mark on one of the player's own marks.
pub(super) fn offer_remove(mut menu: ResMut<FabMenu>) {
    let own = menu.target().is_some_and(|t| t.has(FabCategory::OwnMark));
    if own {
        let icon = FabIcon::Icon("delapouite/trash-can");
        menu.offer(FabItem::new(
            REMOVE,
            icon,
            "Remove Mark",
            fab_slot::REMOVE_MARK,
        ));
    }
}

/// Remove Mark picked: the server is asked to remove it.
pub(super) fn remove_mark(
    mut chosen: MessageReader<FabChosen>,
    mut to_server: MessageWriter<ToServer>,
) {
    for chosen in chosen.read().filter(|c| c.key == REMOVE) {
        if let FabPart::Mark(id) = chosen.target.part {
            to_server.write(ToServer(ClientMessage::Mark(MarkAsk::Remove(id))));
        }
    }
}

/// A mark icon picked: placed on that cell (on the world map, in the middle
/// of that point) in the colour last chosen.
pub(super) fn place_mark(
    mut chosen: MessageReader<FabChosen>,
    preferences: Res<Preferences>,
    mut to_server: MessageWriter<ToServer>,
) {
    for chosen in chosen.read() {
        let Some(key) = chosen.key.strip_prefix(ICON) else {
            continue;
        };
        let (Some(icon), Some(at)) = (MarkIcon::from_key(key), chosen.target.cell) else {
            continue;
        };
        let at = match on_world_map(&chosen.target) {
            true => middle_of_point(at),
            false => at,
        };
        let colour = preferences.mark_colour;
        let ask = MarkAsk::Add { at, icon, colour };
        to_server.write(ToServer(ClientMessage::Mark(ask)));
    }
}
