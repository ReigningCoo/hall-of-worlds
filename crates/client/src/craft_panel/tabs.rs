//! The two tabs: the design tab (`design_page`) and the book tab
//! (`book_page`), one shown at a time.

use crate::dom::{Dom, UiEvent, UiValue};

/// The design tab.
pub const DESIGN: usize = 0;
/// The book tab.
pub const BOOK: usize = 1;

/// The pages, in the tabs' order.
const PAGES: [&str; 2] = ["design_page", "book_page"];

/// Shows tab `tab` of the panel in `form`, `names` being the tabs' words.
pub fn show_tab(dom: &mut Dom, form: &str, names: [&str; 2], tab: usize) {
    dom.set(&format!("{form}/tabs"), "value", names[tab.min(BOOK)]);
    for (at, page) in PAGES.into_iter().enumerate() {
        dom.set_flag(&format!("{form}/{page}"), "hidden", at != tab);
    }
}

/// The tab chosen, if this event is a tab of the panel in `form` chosen.
pub fn chosen_tab(event: &UiEvent, form: &str) -> Option<usize> {
    if event.id.parts() != (form, "tabs") {
        return None;
    }
    match event.value {
        UiValue::Choice { index, .. } => Some(index.min(BOOK)),
        _ => None,
    }
}
