//! Favourites in the recipe book, and its limits: at most `MOST_FAVOURITES`
//! own recipes of each shelf (a craft's, its drafts apart), as favourites
//! aren't counted in `MOST_OWN`; and `tidy`, which holds a loaded book to
//! the same.

use super::{Entry, MOST_OWN, Own, RecipeBook};

/// The most own recipes marked a favourite on each shelf.
pub const MOST_FAVOURITES: usize = 100;

/// Why a recipe can't be marked a favourite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FavouriteRefused {
    /// It isn't in the book.
    NotThere,
    /// Its shelf has `MOST_FAVOURITES` already.
    Full,
}

impl Own {
    /// Whether it is no larger than one that can be made or written now.
    fn fits(&self) -> bool {
        match self {
            Self::Cooking { recipe, .. } => recipe.fits(),
            Self::Alchemy { formula, .. } => formula.fits().is_ok(),
            Self::Draft { .. } => true,
        }
    }
}

impl RecipeBook {
    /// Marks `entry` a favourite, or not: the recipe as the book now has it.
    pub fn set_favourite(
        &mut self,
        entry: &Entry,
        favourite: bool,
    ) -> Result<&Entry, FavouriteRefused> {
        let at = (self.0.iter().position(|e| e.same(entry))).ok_or(FavouriteRefused::NotThere)?;
        if let Entry::Own(own) = &self.0[at]
            && favourite
            && !own.favourite()
        {
            let shelf = own.shelf();
            let marked = |e: &&Entry| matches!(e, Entry::Own(other) if other.shelf() == shelf && other.favourite());
            if self.0.iter().filter(marked).count() >= MOST_FAVOURITES {
                return Err(FavouriteRefused::Full);
            }
        }
        self.0[at].set_favourite(favourite);
        Ok(&self.0[at])
    }

    /// Holds a book loaded from a save to the limits: recipes too large are
    /// dropped, favourites past `MOST_FAVOURITES` lose their mark, and the
    /// oldest past `MOST_OWN` go, as in `remember`.
    pub fn tidy(&mut self) {
        // Each shelf met so far, with its favourites and the rest counted.
        let mut shelves = Vec::new();
        self.0.retain_mut(|entry| {
            let Entry::Own(own) = &*entry else {
                return true;
            };
            if !own.fits() {
                return false;
            }
            let shelf = own.shelf();
            let at = shelves.iter().position(|(s, _, _)| *s == shelf);
            let at = at.unwrap_or_else(|| {
                shelves.push((shelf, 0, 0));
                shelves.len() - 1
            });
            let (_, marked, rest) = &mut shelves[at];
            if entry.favourite() && *marked < MOST_FAVOURITES {
                *marked += 1;
                return true;
            }
            entry.set_favourite(false);
            *rest += 1;
            *rest <= MOST_OWN
        });
    }
}

#[cfg(test)]
mod tests;
