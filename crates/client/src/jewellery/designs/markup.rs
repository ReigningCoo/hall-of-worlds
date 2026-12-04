//! The Designs tab's markup (`craft_panel::craft_designs!`): the design
//! writer on top, a word on what to do, the list (a row per design: what
//! it makes, its name in ink and its options, the star, Use, Remove), and
//! the question before removing.

use crate::dom::Template;
use crate::{craft_designs, html};

pub(super) static DESIGNS_BOOK: Template = html!(
    "jewellery.designs",
    craft_designs!(
        "jewel_designs",
        "Use a design: it goes onto the Make tab, with the tools it is usually made with laid out when the rows are empty; put an ingot or a blank in each row's first step, and cut stones in the Burnisher's boxes. Anyone may write any design; one beyond your Jewellery only has a smaller chance. Favourites stay at the top.",
        "No designs yet. Choose what to make above, name it, and press Write.",
        "Use"
    )
);
