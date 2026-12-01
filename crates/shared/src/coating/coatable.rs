//! What can be coated: what harms by an edge or a point. Blades, arrows and
//! bolts with a cutting or stabbing head, blowgun and spear-thrower darts,
//! thrown darts and chakrams, blunt weapons with spikes, a beak or a lash;
//! never bows, slings or their shot, plain clubs and staves, boomerangs,
//! bolas, nets or lassos, which harm only blunt or not at all.

use crate::combat::Split;
use crate::item::Item;
use crate::item_form::ItemForm;
use crate::ranged::{HeldLauncher, SHEAF};

use super::{AMMO_HITS, WEAPON_HITS};

/// How many thrown darts (or stars, or knives) one paste coats, stacked.
pub const HANDFUL: u32 = 6;

/// How its harming part strikes: a blade's split, an arrow's head's, a thrown
/// thing's own. `None` for what harms by something else (a bow by its arrow)
/// or isn't a weapon.
pub fn harming_split(item: &Item) -> Option<Split> {
    let top = item.top();
    if let Some(ammo) = top.ammo() {
        return Some(ammo.split());
    }
    match &top.form {
        Some(ItemForm::Blade(blade)) => Some(Split::of(blade)),
        Some(ItemForm::Blunt(blunt)) => Some(Split::of_blunt(blunt)),
        Some(ItemForm::Ranged(form)) if form.ammo().is_empty() => {
            HeldLauncher::of(top).and_then(|held| held.launcher.thrown_split())
        }
        _ => None,
    }
}

/// Whether a coating would take on it: something that cuts or stabs.
pub fn coatable(item: &Item) -> bool {
    harming_split(item).is_some_and(|split| split.blunt < 1000)
}

/// How many of it one paste coats: a sheaf of ammunition, a handful of
/// anything else stacked, one weapon.
pub fn pieces_a_coating(item: &Item) -> u32 {
    match (
        item.top().ammo().is_some(),
        item.is_counted() || item.count() > 1,
    ) {
        (true, _) => SHEAF,
        (false, true) => HANDFUL,
        (false, false) => 1,
    }
}

/// Hits each piece's coating lasts: a blade's several, anything shot or
/// thrown as a ranged weapon only the one it lands with.
pub(super) fn hits_for(item: &Item) -> u8 {
    match item.top().form {
        Some(ItemForm::Blade(_) | ItemForm::Blunt(_)) => WEAPON_HITS,
        _ => AMMO_HITS,
    }
}
