//! The Forms tab's markup (`craft_panel::craft_designs!`): the form
//! writer on top, a word on what to do, the list (a row per form: what
//! it makes, its name in ink and its options, the star, Use, Remove), and
//! the question before removing.

use crate::dom::Template;
use crate::{craft_designs, html};

pub(super) static FORMS_BOOK: Template = html!(
    "glassblowing.forms",
    craft_designs!(
        "glass_forms",
        "Use a form: it goes onto the Glassblowing tab, with the tools it is blown with laid out when the row is empty; put a piece of glass in a box. Anyone may write any form; one beyond your Glassblowing only has a smaller chance. Favourites stay at the top.",
        "No forms yet. Choose what to make above, name it, and press Write.",
        "Use"
    )
);
