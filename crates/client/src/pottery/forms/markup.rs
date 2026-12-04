//! The Forms tab's markup (`craft_panel::craft_designs!`): the form writer
//! on top, a word on what to do, the list (a row per form: what it makes,
//! its name in ink and its options, the star, Use, Remove), and the
//! question before removing.

use crate::dom::Template;
use crate::{craft_designs, html};

pub(super) static FORMS_BOOK: Template = html!(
    "pottery.forms",
    craft_designs!(
        "pot_forms",
        "Use a form: it goes onto the Pottery tab, with the wheel and the tools that throw it laid out when the row is empty; put clay and Sand or Grog in the boxes. The Greenware it makes is fired with the same form, the Kiln on the row. Anyone may write any form; one beyond your Pottery only has a smaller chance. Favourites stay at the top.",
        "No forms yet. Choose what to make above, name it, and press Write.",
        "Use"
    )
);
