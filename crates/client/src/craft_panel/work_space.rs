//! A work piece's and a draft's drop spaces, and what the steps make
//! (crafting foundations PR 3): a step's box takes a work piece (a blank,
//! `ItemKind::WorkPiece`) becoming what the draft makes, refused with a
//! reason otherwise (`Refusal`, as `Inputs`' boxes); the draft's space
//! shows the draft loaded from the designs tab as a faint picture of what
//! it makes; after the last step the output is drawn as the next blank or,
//! at the finishing step, the finished item, at its least quality.

use bevy::prelude::*;
use shared::craft::{Draft, WorkForm, WorkHistory, finish, new_work_piece};
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::{Item, Quality};
use shared::material::Material;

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

/// What the last step makes, as its picture shows it, at `quality` (the
/// least, `craft::plan`'s): with `finishing`, the finished item rolled as
/// the server will from the work piece (`craft::finish`); otherwise the
/// next blank, one stage on. The material is the work piece's, else
/// `material` (the stock put in), else the draft's. `None` when there is
/// none, or the rolls refuse the draft.
pub fn output_item(
    (work, material): (Option<&Item>, Option<Material>),
    draft: &Draft,
    (finishing, quality): (bool, Quality),
    (wearer, id): (CreatureKind, Id),
) -> Option<Item> {
    let blank = match work.and_then(Item::work) {
        Some(form) => form.clone(),
        None => WorkForm {
            becomes: draft.kind,
            material: material.or(draft.request.material)?,
            grams: 0,
            materials: quality,
            history: WorkHistory::default(),
            stage: 0,
            construction: draft.request.construction,
            pattern: None,
            jewel: None,
            rolls: None,
            pot: None,
        },
    };
    if blank.becomes != draft.kind {
        return None;
    }
    let stage = blank.stage.saturating_add(1);
    let piece = new_work_piece(WorkForm { stage, ..blank }, quality, id, None);
    if !finishing {
        return Some(piece);
    }
    // Rolled from the work piece's own id, as the server rolls it.
    let mut piece = piece;
    piece.id = work.map_or(id, |work| work.id);
    finish(&piece, draft, quality, wearer, id, None, &mut stand_ins()).ok()
}

#[cfg(test)]
mod tests;
