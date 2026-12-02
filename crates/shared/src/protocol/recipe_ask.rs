//! Reading recipe scrolls into the recipe book and taking recipes out
//! (`shared::recipe`, recipes plan PR 3), marking favourites, and writing
//! alchemy formulas and drafts in.

use serde::{Deserialize, Serialize};

use crate::alchemy::Formula;
use crate::craft::Draft;
use crate::id::Id;
use crate::recipe::{Craft, Entry};

/// A client asking about its recipe book, in turn with its steps. Answered
/// with `Inventory` and `Sheet` (the book is on it), whether or not it could
/// be done; a scroll read is also told as `ServerMessage::RecipeInserted`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecipeAsk {
    /// Read one scroll off the stack `item`, carried or lying in reach, into
    /// the book (`RecipeBook::read`): the scroll is used up.
    Insert { item: Id },
    /// Take this recipe out of the book (`RecipeBook::remove`): a learnt one
    /// read from a scroll gives the scroll back, carried or at the feet.
    Remove(Entry),
    /// Mark this recipe a favourite, or not (`RecipeBook::set_favourite`):
    /// favourites are listed first.
    Favourite { entry: Entry, favourite: bool },
    /// Write this alchemy formula into the book under `name`
    /// (`RecipeBook::write`, crafting panels plan PR 6): any formula the
    /// rules accept (`Formula::check`), whether or not it was ever made,
    /// under a name `recipe::fitting_name` allows.
    Write { formula: Formula, name: String },
    /// Write this draft into the book for `craft` under `name`
    /// (`RecipeBook::write_draft`, crafting foundations PR 3): any craft
    /// that takes drafts (`Craft::takes_drafts`), any draft that fits its
    /// kind (`Draft::fits`), under a name `recipe::fitting_name` allows.
    WriteDraft {
        craft: Craft,
        draft: Draft,
        name: String,
    },
}
