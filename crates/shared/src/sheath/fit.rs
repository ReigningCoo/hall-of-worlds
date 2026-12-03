//! Which weapon a holder takes: one of its kinds (`Hanger::takes_kind`), held
//! in one hand, made for the same size of wielder, and fitting its length. A
//! sheath's or scabbard's blade at most its length and no more than a quarter
//! (at least 5 cm) shorter, so it neither sticks out nor rattles; a frog's
//! haft at most its length, its head stopping it whatever the haft.

use super::{Hanger, SheathForm};
use crate::blade::{Attachment, Hands};
use crate::item::Item;
use crate::item_form::ItemForm;

/// The least a blade may be shorter than its sheath, in mm.
const LEAST_SLACK: u16 = 50;

/// Whether this holder item takes this weapon: by its form, or by kind alone
/// for one without (none is made so).
pub fn takes(holder: &Item, weapon: &Item) -> bool {
    let Some(hanger) = Hanger::of(holder.kind) else {
        return false;
    };
    if holder.made.size != weapon.made.size || weapon.count() > 1 {
        return false;
    }
    match &holder.form {
        Some(ItemForm::Sheath(form)) => fits(form, weapon),
        _ => hanger.takes_kind(weapon.kind) && length(hanger, weapon).is_some(),
    }
}

/// Whether a weapon fits a holder like this, whatever their sizes.
pub fn fits(form: &SheathForm, weapon: &Item) -> bool {
    if !form.hanger.takes_kind(weapon.kind) {
        return false;
    }
    let Some(length) = length(form.hanger, weapon) else {
        return false;
    };
    match form.hanger {
        Hanger::Frog => length <= form.length,
        _ => {
            let slack = (form.length / 4).max(LEAST_SLACK);
            length <= form.length && length + slack >= form.length
        }
    }
}

/// What of the weapon a holder like this measures, in mm: a blade's length
/// for a sheath or scabbard (a grip's, not a shaft's), a haft's for a frog;
/// `None` for one held in both hands or with no form saying.
pub(super) fn length(hanger: Hanger, weapon: &Item) -> Option<u16> {
    match (&weapon.form, hanger) {
        (Some(ItemForm::Blade(blade)), Hanger::Frog) => {
            (blade.hands != Hands::Two).then_some(blade.handle)
        }
        (Some(ItemForm::Blade(blade)), _) => {
            let grip = blade.attachment() == Attachment::Tang;
            (blade.hands != Hands::Two && grip).then_some(blade.blade)
        }
        (Some(ItemForm::Blunt(blunt)), Hanger::Frog) => {
            (blunt.hands != Hands::Two).then_some(blunt.handle)
        }
        _ => None,
    }
}
