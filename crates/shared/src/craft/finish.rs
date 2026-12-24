//! The finishing step (owner): the item made from a work piece and its draft
//! (`item_form::try_make_item`), at the quality the process settled, its
//! material the work piece's, the draft's options its tools decided kept
//! (`OptionTable::kept`) and the rest rolled from the work piece's own seed,
//! which both sides know and cancelling never changes.

use super::Draft;
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};
use crate::item_form::{Field, ItemOrder, Refused, fields, try_make_item};
use crate::rng::Seed;

/// Why a work piece can't be finished into a draft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinishRefused {
    /// It isn't a work piece.
    NotWorkPiece,
    /// It will become another kind than the draft's.
    OtherKind,
    /// What is kept can't be made (`item_form::Refused`).
    Request(Refused),
}

/// The seed the finished item's open options are rolled from: the work
/// piece's own (`Item::rolls_from`), so finishing it again rolls the same.
pub fn finish_seed(work_piece: Id) -> Seed {
    work_piece.seed().derive("finish")
}

/// The item a work piece finishes into, with id `id`: `draft`'s kind, size
/// and request, which the caller has cut down to the options the process's
/// tools decided (`OptionTable::kept`), the work piece's
/// material when the kind takes one, at `quality`, made for `wearer`. Never
/// magical, blessed or cursed: plain at its quality, clear for enchanting
/// later (a potion's quench comes after, `Quench::apply`).
pub fn finish(
    work_piece: &Item,
    draft: &Draft,
    quality: Quality,
    wearer: CreatureKind,
    id: Id,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Result<Item, FinishRefused> {
    let work = work_piece.work().ok_or(FinishRefused::NotWorkPiece)?;
    if work.becomes != draft.kind {
        return Err(FinishRefused::OtherKind);
    }
    let mut request = draft.request;
    if fields(draft.kind).contains(&Field::Material) {
        request.material = Some(work.material);
    }
    let order = ItemOrder {
        size: draft.size,
        request,
        ..ItemOrder::plain(draft.kind, quality)
    };
    let seed = finish_seed(work_piece.rolls_from());
    try_make_item(&order, wearer, id, seed, made_at, new_id).map_err(FinishRefused::Request)
}
