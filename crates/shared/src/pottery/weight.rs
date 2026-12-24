//! What a pot will weigh fired: its usual make, rolled from its Greenware's
//! finishing seed (`craft::finish_seed`) as the firing will finish it, so
//! forming takes the clay for it and firing the glaze for it.

use super::request_for;
use crate::craft::{Draft, finish_seed};
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::Quality;
use crate::item_form::{ItemOrder, try_make_item};
use crate::material::Material;

/// The draft a pot is finished from: its request cut down to what the
/// wheel decided, in `body`.
pub fn finishing_draft(draft: &Draft, body: Material) -> Draft {
    Draft {
        request: request_for(draft, body),
        ..*draft
    }
}

/// What the fired pot would weigh, rolled from `rolls` (the Greenware's
/// `Item::rolls_from`); `None`
/// when it can't be made so.
pub fn fired_grams(draft: &Draft, body: Material, rolls: Id) -> Option<u32> {
    let draft = finishing_draft(draft, body);
    let order = ItemOrder {
        size: draft.size,
        request: draft.request,
        ..ItemOrder::plain(draft.kind, Quality::Common)
    };
    let mut ids = stand_ins();
    let made = try_make_item(
        &order,
        CreatureKind::Human,
        Id::stand_in(0),
        finish_seed(rolls),
        None,
        &mut ids,
    );
    made.ok().map(|item| item.own_weight())
}
