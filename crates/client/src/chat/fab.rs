//! Tell in the menu of choices (`common::FabMenu`), on another player's
//! character (`Player`): their conversation's tab opened and chosen, the
//! panel open, with the keyboard in its box, as a click on their name does.

use bevy::prelude::*;

use super::markup::SayBox;
use super::state::Chat;
use crate::common::{FabCategory, FabChosen, FabIcon, FabItem, FabMenu, Preferences, fab_slot};
use crate::widgets::TextFocus;

const TELL: &str = "tell";

/// Offers Tell on another player.
pub(super) fn offer_tell(mut menu: ResMut<FabMenu>) {
    if menu.target().is_some_and(|t| t.has(FabCategory::Player)) {
        let icon = FabIcon::Icon("lorc/conversation");
        menu.offer(FabItem::new(TELL, icon, "Tell", fab_slot::TELL));
    }
}

/// Tell picked: their tab, ready to answer.
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    mut chat: ResMut<Chat>,
    mut preferences: ResMut<Preferences>,
    mut focus: ResMut<TextFocus>,
    boxes: Query<Entity, With<SayBox>>,
) {
    for chosen in chosen.read().filter(|chosen| chosen.key == TELL) {
        let tab = chat.tell_tab(&chosen.target.name);
        chat.choose(tab);
        if preferences.chat.closed {
            preferences.chat.closed = false;
        }
        focus.0 = boxes.iter().next();
    }
}
