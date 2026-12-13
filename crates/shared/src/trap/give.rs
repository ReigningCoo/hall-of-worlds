//! Making a trap item's form as asked (`item_form::give_form_to`'s arm) and
//! what can be asked for (`item_form::choices`' arm).

use super::{TrapForm, TrapPiece};
use crate::item::ItemKind;
use crate::item_form::{Choices, Field, Refused, RollRequest};
use crate::rng::Rng;

/// A trap item of `kind`: the piece asked for, else one of its kind's rolled.
/// Refused for a piece of the other kind or one that is no item (a pit).
pub fn trap_to(rng: &mut Rng, kind: ItemKind, request: &RollRequest) -> Result<TrapForm, Refused> {
    let pieces = TrapPiece::of_kind(kind);
    let piece = match request.trap {
        Some(piece) if pieces.contains(&piece) => piece,
        Some(_) => return Err(Refused(Field::Trap)),
        None => pieces[rng.range_u64(0, pieces.len() as u64) as usize],
    };
    Ok(TrapForm { piece })
}

/// Every piece of `kind` that can be an item.
pub fn trap_choices(kind: ItemKind) -> Choices {
    Choices {
        traps: TrapPiece::of_kind(kind),
        ..Choices::default()
    }
}
