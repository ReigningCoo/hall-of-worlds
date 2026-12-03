//! The Patterns tab's markup (`craft_panel::craft_designs!`): the pattern
//! writer on top, a word on what to do, the list (a row per pattern: what
//! it makes, its name in ink and its options, the star, Use, Remove), and
//! the question before removing.

use crate::dom::Template;
use crate::{craft_designs, html};

pub(super) static PATTERNS_BOOK: Template = html!(
    "smithing.patterns",
    craft_designs!(
        "patterns",
        "Use a pattern: it goes onto the Smithing tab, with the steps shaping its blank laid out when the row is empty; put an ingot in a box to shape it, or the blank to finish it. Anyone may write any pattern; one beyond your Weaponsmithing, Armoursmithing or Blacksmithing only has a smaller chance. Favourites stay at the top.",
        "No patterns yet. Choose what to make above, name it, and press Write.",
        "Use"
    )
);
