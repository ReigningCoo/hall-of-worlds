//! What slows or stops decay (owner): nothing decays while it is still
//! maturing (an intermediate's rest clock still changing it); salting keeps
//! meat far longer and stops a hide rotting; dried noodles and finished
//! cheese, miso and moromi keep as well.

use super::rules;
use crate::butchery::Piece;
use crate::food::Curve;
use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;

/// How many times longer what is preserved lasts. First guess.
pub const PRESERVED_TIMES: u64 = 10;

/// How long an item lasts on its clock now, and whether warmth paces it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Life {
    /// Seconds at the usual pace from perfect to spoiled.
    pub seconds: u64,
    pub warmth: bool,
}

/// How `item` decays now: `None` if it doesn't, is still maturing or is
/// kept from decaying (a salted hide).
pub fn lifetime(item: &Item) -> Option<Life> {
    let rule = rules(item).decay?;
    if maturing(item) || (item.decay.salted && is_hide(item)) {
        return None;
    }
    let times = match item.decay.salted || preserved(item) {
        true => PRESERVED_TIMES,
        false => 1,
    };
    Some(Life {
        seconds: rule.seconds * times,
        warmth: rule.warmth,
    })
}

/// Whether its rest clock is still changing it (dough proving, noodles
/// drying, milk setting, cheese ageing).
pub fn maturing(item: &Item) -> bool {
    let Some(rest) = item.food().and_then(|food| food.rest.as_ref()) else {
        return false;
    };
    match rest.kind.curve() {
        Curve::Stable => false,
        Curve::Ages { every, most } => rest.seconds() / every.max(1) < most,
        _ => true,
    }
}

/// Kept by how it was made: dried noodles, and what has finished ageing.
fn preserved(item: &Item) -> bool {
    let Some(rest) = item.food().and_then(|food| food.rest.as_ref()) else {
        return false;
    };
    matches!(rest.kind.curve(), Curve::Ages { .. }) || rest.kind == crate::food::Rest::DriedNoodles
}

/// Whether it is a raw hide from a corpse.
pub fn is_hide(item: &Item) -> bool {
    matches!(&item.form, Some(ItemForm::Butchered(form)) if form.piece == Piece::Hide)
}

/// Whether salting would keep it: meat and raw hides not yet salted.
pub fn saltable(item: &Item) -> bool {
    !item.decay.salted && (item.kind == ItemKind::Meat || is_hide(item))
}
