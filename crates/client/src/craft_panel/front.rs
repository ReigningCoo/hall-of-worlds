//! Craft panels come in front of the Character panel that opens with them,
//! and of one opened over them later, so that it never covers Start and
//! Clear: things are dragged from it, and a press on it brings it back.

use bevy::prelude::*;

use crate::dom::Dom;
use crate::widgets::UiId;

/// The crafts' forms, each with its panel at `<form>/panel`.
const FORMS: [&str; 9] = [
    "alchemy",
    "cooking",
    "glassblowing",
    "jewellery",
    "leatherwork",
    "pottery",
    "smithing",
    "tailoring",
    "woodwork",
];

/// How many frames after either opens they come in front: by then the other,
/// asked for with it, has been built or brought to the front.
const FRONT_AFTER: u8 = 3;

/// The craft panels, by `FORMS`, in the order they were opened, and in how many
/// frames they come in front (0: they have).
#[derive(Default)]
pub(super) struct Opened {
    order: Vec<usize>,
    front_in: u8,
}

impl Opened {
    /// The panel of `form` has just been built.
    fn built(&mut self, form: &str) {
        let craft = FORMS.iter().position(|&craft| craft == form);
        if let Some(craft) = craft {
            self.order.retain(|&open| open != craft);
            self.order.push(craft);
        }
        if craft.is_some() || form == "inventory" {
            self.front_in = FRONT_AFTER;
        }
    }

    /// A frame on: whether they come in front now.
    fn due(&mut self) -> bool {
        let last = self.front_in == 1;
        self.front_in = self.front_in.saturating_sub(1);
        last
    }
}

/// Brings the craft panels open in front, the last opened foremost, once one
/// or the Character panel has opened.
pub(super) fn come_in_front(
    new: Query<&UiId, Added<UiId>>,
    all: Query<&UiId>,
    mut opened: Local<Opened>,
    mut dom: Dom,
) {
    for id in &new {
        if let (form, "panel") = id.parts() {
            opened.built(form);
        }
    }
    if !opened.due() {
        return;
    }
    let still = |form: &str| all.iter().any(|id| id.parts() == (form, "panel"));
    opened.order.retain(|&craft| still(FORMS[craft]));
    for &craft in &opened.order {
        dom.raise(&format!("{}/panel", FORMS[craft]));
    }
}

#[cfg(test)]
mod tests;
