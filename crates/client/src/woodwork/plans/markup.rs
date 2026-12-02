//! The Plans tab's markup (`craft_panel::craft_designs!`): the plan writer
//! on top, a word on what to do, the list (a row per plan: what it makes,
//! its name in ink and its options, the star, Use, Remove), and the question
//! before removing.

use crate::dom::Template;
use crate::{craft_designs, html};

pub(super) static PLANS_BOOK: Template = html!(
    "woodwork.plans",
    craft_designs!(
        "plans",
        "Use a plan: it goes onto the Woodwork tab, with the tools it needs laid out when the row is empty; then put its wood in the boxes. Anyone may write any plan; one beyond your Woodwork skill only has a smaller chance. Favourites stay at the top.",
        "No plans yet. Choose what to make above, name it, and press Write.",
        "Use"
    )
);
