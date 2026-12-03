//! A Tannery's Vat as the server keeps it (leatherwork plan PR 5): the
//! hides soaking in it, each with whose it is when the Vat is a town's
//! virtual one, shared by everyone in town but showing each only their own.

use serde::{Deserialize, Serialize};

use super::Soaking;
use crate::id::Id;

/// How many hides one Vat holds at once (Claude's first guess): a real
/// Tannery's for everyone, a town's for each character.
pub const VAT_HIDES: usize = 4;

/// One hide in a Vat.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VatHide {
    /// The character it is kept for in a town's virtual Vat; `None` in a
    /// real Tannery's, where anyone may take it out.
    #[serde(default)]
    pub owner: Option<Id>,
    pub soaking: Soaking,
}

impl VatHide {
    /// Whether `character` sees it (and may take it out once ready).
    pub fn is_for(&self, character: Id) -> bool {
        self.owner.is_none_or(|owner| owner == character)
    }
}

/// The hides `character` sees in `vat`.
pub fn seen_in(vat: &[VatHide], character: Id) -> Vec<Soaking> {
    (vat.iter().filter(|hide| hide.is_for(character)))
        .map(|hide| hide.soaking.clone())
        .collect()
}

/// Whether `character` may put another hide into `vat`.
pub fn has_room(vat: &[VatHide], character: Id) -> bool {
    vat.iter().filter(|hide| hide.is_for(character)).count() < VAT_HIDES
}

/// Takes out of `vat` every hide `character` sees that is ready at game
/// minute `now`, in the order they went in.
pub fn take_ready(vat: &mut Vec<VatHide>, character: Id, now: u64) -> Vec<Soaking> {
    let mut taken = Vec::new();
    vat.retain(|hide| {
        let out = hide.is_for(character) && hide.soaking.is_ready(now);
        if out {
            taken.push(hide.soaking.clone());
        }
        !out
    });
    taken
}
