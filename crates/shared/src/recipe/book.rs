//! `RecipeBook`: the recipes one character knows, saved on their sheet
//! (`Sheet::book`), latest first. Learnt ones come from reading a scroll
//! (which is used up) or from elsewhere later; own ones are every process
//! they cooked well, the same process again moving to the front, and every
//! alchemy formula written (crafting panels plan PR 6, `write`), at most
//! `MOST_OWN` of each craft kept. Removing a learnt one read from a scroll gives the scroll
//! back. Any may be a favourite: `listed` puts favourites first.

use serde::{Deserialize, Serialize};

use super::{Craft, RecipeForm};
use crate::alchemy::Formula;
use crate::cooking::{DishName, Recipe};
use crate::item::Item;

/// The most own recipes kept of each craft: the oldest go first.
pub const MOST_OWN: usize = 100;

/// A recipe a character worked out themselves: what they did, and what it
/// was named as when made (generic dishes too).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Own {
    Cooking {
        recipe: Recipe,
        name: DishName,
        /// Marked a favourite (none in older saves).
        #[serde(default)]
        favourite: bool,
    },
    /// An alchemy formula written down on the Mix tab, with the name the
    /// player gave it (crafting panels plan PR 6, the Codex).
    Alchemy {
        formula: Formula,
        name: String,
        #[serde(default)]
        favourite: bool,
    },
    /// A draft (`shared::craft::Draft`, crafting foundations PR 2): an
    /// item's design for an item craft, named by the player. Each craft's
    /// kept apart, at most `MOST_OWN` of each.
    Draft {
        craft: Craft,
        draft: crate::craft::Draft,
        name: String,
        #[serde(default)]
        favourite: bool,
    },
    // New kinds go at the end: messages carry one by its place in this list.
}

impl Own {
    pub fn craft(&self) -> Craft {
        match self {
            Self::Cooking { .. } => Craft::Cooking,
            Self::Alchemy { .. } => Craft::Alchemy,
            Self::Draft { craft, .. } => *craft,
        }
    }

    /// Whether it is the same process as `other`, whatever each was named.
    pub fn same(&self, other: &Own) -> bool {
        match (self, other) {
            (Self::Cooking { recipe: a, .. }, Self::Cooking { recipe: b, .. }) => a == b,
            (Self::Alchemy { formula: a, .. }, Self::Alchemy { formula: b, .. }) => a == b,
            (
                Self::Draft {
                    craft: c, draft: a, ..
                },
                Self::Draft {
                    craft: d, draft: b, ..
                },
            ) => c == d && a == b,
            _ => false,
        }
    }

    /// Whether it is marked a favourite.
    pub fn favourite(&self) -> bool {
        match self {
            Self::Cooking { favourite, .. }
            | Self::Alchemy { favourite, .. }
            | Self::Draft { favourite, .. } => *favourite,
        }
    }

    fn favourite_mut(&mut self) -> &mut bool {
        match self {
            Self::Cooking { favourite, .. }
            | Self::Alchemy { favourite, .. }
            | Self::Draft { favourite, .. } => favourite,
        }
    }
}

/// One recipe in the book.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Entry {
    /// A real dish's recipe, learnt: from a scroll (given back if removed)
    /// or not.
    Learnt {
        craft: Craft,
        dish: String,
        scroll: bool,
        /// Marked a favourite (none in older saves).
        #[serde(default)]
        favourite: bool,
    },
    /// A process the character cooked.
    Own(Own),
}

impl Entry {
    /// Whether it is the same recipe as `other`: a learnt one by its craft
    /// and dish, an own one by its process.
    pub fn same(&self, other: &Entry) -> bool {
        match (self, other) {
            (
                Self::Learnt { craft, dish, .. },
                Self::Learnt {
                    craft: c, dish: d, ..
                },
            ) => craft == c && dish == d,
            (Self::Own(a), Self::Own(b)) => a.same(b),
            _ => false,
        }
    }

    /// Whether it is marked a favourite.
    pub fn favourite(&self) -> bool {
        match self {
            Self::Learnt { favourite, .. } => *favourite,
            Self::Own(own) => own.favourite(),
        }
    }

    fn set_favourite(&mut self, to: bool) {
        match self {
            Self::Learnt { favourite, .. } => *favourite = to,
            Self::Own(own) => *own.favourite_mut() = to,
        }
    }

    /// The craft it is for.
    pub fn craft(&self) -> Craft {
        match self {
            Self::Learnt { craft, .. } => *craft,
            Self::Own(own) => own.craft(),
        }
    }
}

/// Why a scroll can't be read into the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refused {
    /// It isn't a recipe scroll.
    NotAScroll,
    /// Its dish has no recipe (a server's table without it).
    Unknown,
    /// The book has it already: the scroll is kept.
    Known,
}

/// What removing a recipe gives back: the scroll it was read from, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removed {
    pub scroll: Option<RecipeForm>,
}

/// Every recipe one character knows, latest first: none in older saves.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RecipeBook(Vec<Entry>);

impl RecipeBook {
    /// Reads a scroll into the book, to the front. The caller uses the
    /// scroll up when this succeeds.
    pub fn read(&mut self, scroll: &Item) -> Result<(), Refused> {
        let form = scroll.recipe().ok_or(Refused::NotAScroll)?;
        if !form.is_known() {
            return Err(Refused::Unknown);
        }
        match self.learn(form, true) {
            true => Ok(()),
            false => Err(Refused::Known),
        }
    }

    /// Learns `form`'s recipe, from a scroll or not; `false` if known.
    pub fn learn(&mut self, form: &RecipeForm, scroll: bool) -> bool {
        if self.knows(form) {
            return false;
        }
        let entry = Entry::Learnt {
            craft: form.craft,
            dish: form.dish.clone(),
            scroll,
            favourite: false,
        };
        self.0.insert(0, entry);
        true
    }

    /// Whether `form`'s recipe is learnt.
    pub fn knows(&self, form: &RecipeForm) -> bool {
        self.0.iter().any(|entry| {
            matches!(entry, Entry::Learnt { craft, dish, .. }
                if *craft == form.craft && *dish == form.dish)
        })
    }

    /// Remembers a process just made well: to the front, replacing the same
    /// process made before (a favourite still), the oldest own ones beyond
    /// `MOST_OWN` of its craft dropped (favourites are kept, and not
    /// counted), so one craft never pushes another's out.
    pub fn remember(&mut self, own: Own) {
        // Each craft's own recipes, and its drafts apart, keep `MOST_OWN`.
        let shelf = |own: &Own| (own.craft(), matches!(own, Own::Draft { .. }));
        let kept_on = shelf(&own);
        let mut entry = Entry::Own(own);
        let before = self.0.iter().position(|old| old.same(&entry));
        if let Some(at) = before {
            entry.set_favourite(self.0.remove(at).favourite());
        }
        self.0.insert(0, entry);
        let mut kept = 0;
        self.0.retain(|entry| match entry {
            Entry::Own(own) if shelf(own) == kept_on && !entry.favourite() => {
                kept += 1;
                kept <= MOST_OWN
            }
            _ => true,
        });
    }

    /// Remembers a cooking process (`Recipe::normalised`) and what it made.
    pub fn remember_cooking(&mut self, recipe: Recipe, name: DishName) {
        let recipe = recipe.normalised();
        let favourite = false;
        self.remember(Own::Cooking {
            recipe,
            name,
            favourite,
        });
    }

    /// Takes `entry` out of the book: what comes back, or `None` if it isn't
    /// in it.
    pub fn remove(&mut self, entry: &Entry) -> Option<Removed> {
        let at = self.0.iter().position(|e| e.same(entry))?;
        let scroll = match self.0.remove(at) {
            Entry::Learnt {
                craft,
                dish,
                scroll: true,
                ..
            } => Some(RecipeForm { craft, dish }),
            _ => None,
        };
        Some(Removed { scroll })
    }

    /// Marks `entry` a favourite, or not: `false` if it isn't in the book.
    pub fn set_favourite(&mut self, entry: &Entry, favourite: bool) -> bool {
        let found = self.0.iter_mut().find(|e| e.same(entry));
        found.map(|e| e.set_favourite(favourite)).is_some()
    }

    /// Every recipe as the book lists it: favourites first, then the rest,
    /// each latest first.
    pub fn listed(&self) -> impl Iterator<Item = &Entry> {
        let favourites = self.0.iter().filter(|e| e.favourite());
        favourites.chain(self.0.iter().filter(|e| !e.favourite()))
    }

    /// Every recipe, latest first.
    pub fn iter(&self) -> impl Iterator<Item = &Entry> {
        self.0.iter()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
