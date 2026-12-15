//! Examine, on anything with a name: says what it is (by touch there is no
//! hover box to read). Later modules may say more.

use bevy::prelude::*;

use crate::common::{FabCategory, FabChosen, FabIcon, FabItem, FabMenu, fab_slot};
use crate::notices::Notify;

const KEY: &str = "examine";

/// Offers Examine for anything named.
pub fn offer_examine(mut menu: ResMut<FabMenu>) {
    if !menu.target().is_some_and(|t| t.has(FabCategory::Named)) {
        return;
    }
    let icon = FabIcon::Icon("lorc/magnifying-glass");
    menu.offer(FabItem::new(KEY, icon, "Examine", fab_slot::EXAMINE));
}

/// Examining says the thing's name.
pub fn examine(mut chosen: MessageReader<FabChosen>, mut notify: MessageWriter<Notify>) {
    for chosen in chosen.read().filter(|c| c.key == KEY) {
        notify.write(Notify(chosen.target.name.clone()));
    }
}
