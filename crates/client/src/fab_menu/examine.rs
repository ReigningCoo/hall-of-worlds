//! Examine, on anything with a name: says what it is (by touch there is no
//! hover box to read); on an item, opens its popup locked
//! (`common::ExamineItem`, `item_popup`). Later modules may say more.

use bevy::prelude::*;

use crate::common::{
    ExamineItem, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, fab_slot, in_interface,
};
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

/// Examining says the thing's name, or opens an item's popup.
pub fn examine(
    mut chosen: MessageReader<FabChosen>,
    scale: Res<UiScale>,
    (mut notify, mut popup): (MessageWriter<Notify>, MessageWriter<ExamineItem>),
) {
    for chosen in chosen.read().filter(|c| c.key == KEY) {
        let target = &chosen.target;
        match target.item() {
            Some(item) => {
                let at = in_interface(target.at, &scale);
                popup.write(ExamineItem(item.clone(), at));
            }
            None => {
                notify.write(Notify(target.name.clone()));
            }
        }
    }
}
