//! The Designs tab's markup (`craft_panel::craft_designs!`): the design
//! writer on top, a word on what to do, the list (a row per design: what
//! it makes, its name in ink and its options, the star, Use, Remove), and
//! the question before removing.

use crate::dom::Template;
use crate::{craft_designs, html};

pub(super) static DESIGNS_BOOK: Template = html!(
    "tailoring.designs",
    craft_designs!(
        "designs",
        "Use a design: it goes onto the Tailoring tab, with the tools it is made with laid out when the row is empty; put cloth and thread in the boxes. Anyone may write any design; one beyond your Tailoring only has a smaller chance. Favourites stay at the top.",
        "No designs yet. Choose what to make above, name it, and press Write.",
        "Use"
    )
);
