use crate::dom::Template;
use crate::{craft_book, craft_name_box, craft_side, craft_tabs, html};

static PANEL: Template = html!(
    "craft_panel.sample",
    concat!(
        r#"<form id="sample"><panel id="panel" title="Sample" moveable>"#,
        craft_tabs!("Design", "Book"),
        r#"<div id="design_page">"#,
        craft_name_box!(),
        craft_side!(r#"<button id="save" class="main">Save</button>"#),
        r#"</div><canvas id="book_page" hidden/></panel></form>"#
    )
);

static BOOK: Template = html!(
    "craft_panel.book",
    craft_book!(
        "sample_book",
        "Words.",
        "Empty.",
        "Remove it",
        "ability",
        "Edit"
    )
);

#[test]
fn the_shared_pieces_are_good_markup() {
    PANEL.assert_good();
    BOOK.assert_good();
}
