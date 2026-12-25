//! A work piece's and a draft's drop spaces (crafting foundations PR 3): a
//! step's box takes a work piece (a blank, `ItemKind::WorkPiece`) becoming
//! what the draft makes, refused with a reason otherwise (`Refusal`, as
//! `Inputs`' boxes); the draft's space shows the draft loaded from the
//! designs tab as a faint picture of what it makes.

use bevy::prelude::*;
use shared::craft::Draft;
use shared::item::Item;

use super::inputs::Refusal;
use super::picture::{EMPTY_TINT, space_shown};
use crate::dom::SlotShown;

/// Whether a box for a work piece takes `item` while `draft` is loaded.
/// No panel keeps work pieces yet (Woodwork's parts are wood stock).
#[allow(dead_code)]
pub fn work_refusal(item: &Item, draft: Option<&Draft>) -> Result<(), Refusal> {
    let Some(work) = item.work() else {
        return Err("Only a work piece goes here");
    };
    match draft {
        Some(draft) if work.becomes != draft.kind => Err("This work piece becomes something else"),
        _ => Ok(()),
    }
}

/// The draft's space: the picture of what it makes, faint as a design is
/// not a thing, or the empty space's icon; `aim` as `space_shown`'s.
pub fn draft_shown(made: Option<&Item>, icon: Handle<Image>, aim: Option<bool>) -> SlotShown {
    let mut shown = space_shown(made.map(|item| (item, 1)), icon, aim);
    if let Some(thing) = shown.thing.as_mut() {
        thing.faded = true;
    }
    shown.icon_tint = EMPTY_TINT;
    shown
}

#[cfg(test)]
mod tests;
