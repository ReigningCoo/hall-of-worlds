//! Mark ▸ in the menu of choices: on walkable ground, a submenu of the ten
//! mark icons placing one on that cell in the colour last chosen. Marks are
//! only in the wilderness (owner), so elsewhere it is grey.

use bevy::prelude::*;
use shared::map_mark::{MarkIcon, may_add_by_hand};
use shared::protocol::{ClientMessage, MarkAsk};

use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, MapMarks,
    Preferences, Wording, fab_slot,
};
use crate::connection::ToServer;

const GROUP: &str = "mark";
const ICON: &str = "mark.icon.";

/// An icon's name: "Flag".
fn label(icon: MarkIcon) -> String {
    let key = icon.key();
    let mut letters = key.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// Offers Mark ▸ on walkable ground: grey outside the wilderness, or at the
/// most marks by hand.
pub(super) fn offer_mark(
    mut menu: ResMut<FabMenu>,
    dungeon: Res<CurrentDungeon>,
    marks: Res<MapMarks>,
    wording: Res<Wording>,
) {
    if !menu.target().is_some_and(|t| t.has(FabCategory::Walkable)) {
        return;
    }
    let state = if !dungeon.is_wilderness() {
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

/// A mark icon picked: placed on that cell in the colour last chosen.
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
        let colour = preferences.mark_colour;
        let ask = MarkAsk::Add { at, icon, colour };
        to_server.write(ToServer(ClientMessage::Mark(ask)));
    }
}
