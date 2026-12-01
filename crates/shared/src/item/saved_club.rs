//! A throwing club saved as a ranged weapon (before blunt weapons plan PR 4,
//! 2026-12-01): the knobkerrie, rungu, waddy and throwing club are blunt clubs
//! now, swung with Attack and thrown with Ranged Attack (`ranged::thrown_blunt`).
//! Read back, one becomes the blunt club of its name, made at its size from its
//! id, keeping its wood. Throwing sticks (the kylie, the valari) stay ranged.

use crate::item::{Item, ItemKind};
use crate::item_form::{ItemForm, Limits, give_commission};
use crate::ranged::Design;

/// The blunt club an old ranged design is now, if it moved.
fn moved(design: Design) -> Option<&'static str> {
    Some(match design {
        Design::ThrowingClub => "Throwing Club",
        Design::Knobkerrie => "Knobkerrie",
        Design::Rungu => "Rungu",
        Design::Waddy => "Waddy",
        _ => return None,
    })
}

/// Makes `item` the blunt club it now is, if it was saved as one of the
/// ranged throwing clubs that moved.
pub(super) fn fix_old_throwing_club(item: &mut Item) {
    if item.kind != ItemKind::ThrowingClub {
        return;
    }
    let Some(ItemForm::Ranged(old)) = &item.form else {
        return;
    };
    let (Some(name), wood) = (moved(old.design), old.main) else {
        return;
    };
    let size = item.made.size;
    let made = give_commission(item, name, size, &Limits::NONE);
    assert!(made, "every moved throwing club is a blunt club row");
    if let Some(ItemForm::Blunt(club)) = &mut item.form {
        club.haft_material = wood;
    }
}

#[cfg(test)]
mod tests;
