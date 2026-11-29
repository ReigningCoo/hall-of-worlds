//! Each row's picture: what its formula makes by the rules (herbs at
//! Common, `Formula::check`) at its least quality, kept in
//! `common::KnownItems` under a stand-in id so the row's `object` shows it,
//! with its popup on resting the pointer there.

use shared::alchemy::{AlchemySkills, Formula, Planned};
use shared::herb::Herbs;
use shared::id::Id;

use super::super::words::product_item;
use crate::common::KnownItems;

/// What tells the Codex's stand-in ids from others' (`Id::stand_in`).
const CODEX_MARK: u64 = 0xC0DE << 48;

/// The stand-in id of row `at`'s product.
pub(super) fn picture_id(at: usize) -> Id {
    Id::stand_in(CODEX_MARK | at as u64)
}

/// Keeps row `at`'s product for its picture, and gives the `object`'s
/// `for`: empty (no picture) when it makes nothing.
pub(super) fn keep_picture(known: &mut KnownItems, at: usize, planned: Option<&Planned>) -> String {
    let Some(mut item) = planned.and_then(product_item) else {
        return String::new();
    };
    let id = picture_id(at);
    item.id = id;
    known.keep(id, item);
    id.to_string()
}

/// What `formula` makes now by the rules, if they allow it.
pub(super) fn planned(formula: &Formula, herbs: &Herbs, skills: AlchemySkills) -> Option<Planned> {
    formula.check(herbs, skills).ok()
}
