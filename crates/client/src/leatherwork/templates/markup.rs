//! The Templates tab's markup (`craft_panel::craft_designs!`): the template
//! writer on top, a word on what to do, the list (a row per template: what
//! it makes, its name in ink and its options, the star, Use, Remove), and
//! the question before removing.

use crate::dom::Template;
use crate::{craft_designs, html};

pub(super) static TEMPLATES_BOOK: Template = html!(
    "leatherwork.templates",
    craft_designs!(
        "templates",
        "Use a template: it goes onto the Work tab, with the tools it is made with laid out when the row is empty; put leather and the rest in the boxes. Anyone may write any template; one beyond your Leatherwork only has a smaller chance. Favourites stay at the top.",
        "No templates yet. Choose what to make above, name it, and press Write.",
        "Use"
    )
);
