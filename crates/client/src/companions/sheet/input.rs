//! The panel's tabs: the page chosen shows, the others are hidden.

use bevy::prelude::*;

use super::markup::PAGES;
use crate::dom::{Dom, UiEvent, UiValue};

pub(super) fn switch_pages(mut events: MessageReader<UiEvent>, mut dom: Dom) {
    for event in events.read() {
        let (("companion_sheet", "tabs"), UiValue::Choice { index, .. }) =
            (event.id.parts(), &event.value)
        else {
            continue;
        };
        for (at, page) in PAGES.iter().enumerate() {
            dom.set_flag(page, "hidden", at != *index);
        }
    }
}
