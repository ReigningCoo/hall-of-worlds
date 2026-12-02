//! Writing an alchemy formula into the recipe book (crafting panels plan
//! PR 6, the Codex): any formula the rules accept, under a name the player
//! gives it, kept as an own recipe of Alchemy (`MOST_OWN` of them, apart
//! from cooking's).

use super::{Own, RecipeBook};
use crate::alchemy::Formula;

/// The most characters a written recipe's name may have (the Name box's).
pub const MOST_NAME_CHARS: usize = 40;

/// The name as it is kept, trimmed, or `None` if it may not be one: empty,
/// longer than `MOST_NAME_CHARS`, or holding control characters.
pub fn fitting_name(name: &str) -> Option<String> {
    let name = name.trim();
    let fits = !name.is_empty()
        && name.chars().count() <= MOST_NAME_CHARS
        && !name.chars().any(char::is_control);
    fits.then(|| name.to_owned())
}

impl RecipeBook {
    /// Writes `formula` in under `name` (already `fitting_name`), to the
    /// front: the same formula written before is renamed, keeping its mark.
    pub fn write(&mut self, formula: Formula, name: String) {
        self.remember(Own::Alchemy {
            formula,
            name,
            favourite: false,
        });
    }

    /// Remembers a draft for `craft` (crafting foundations PR 2), to the
    /// front; the same draft again only renamed. The caller checks the name
    /// with `fitting_name`.
    pub fn write_draft(&mut self, craft: super::Craft, draft: crate::craft::Draft, name: String) {
        self.remember(Own::Draft {
            craft,
            draft,
            name,
            favourite: false,
        });
    }
}
