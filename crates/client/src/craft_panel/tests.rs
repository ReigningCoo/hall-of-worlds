use crate::dom::Template;
use crate::{
    craft_book, craft_designs, craft_name_box, craft_run_buttons, craft_side, craft_tabs, html,
};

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

static ONE_TAB: Template = html!(
    "craft_panel.one_tab",
    concat!(
        r#"<form id="one"><panel id="panel" title="One" moveable>"#,
        craft_tabs!("Mix"),
        r#"<div id="design_page">"#,
        craft_side!("220", craft_run_buttons!()),
        r#"</div></panel></form>"#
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

static DESIGNS: Template = html!(
    "craft_panel.designs",
    craft_designs!("sample_plans", "Words.", "Empty.", "Use")
);

#[test]
fn the_shared_pieces_are_good_markup() {
    PANEL.assert_good();
    ONE_TAB.assert_good();
    BOOK.assert_good();
    DESIGNS.assert_good();
}

#[test]
fn one_fewer_is_fewer_than_the_count_shown() {
    let mut count = 10;
    assert!(super::press_count("fewer", &mut count, 3));
    assert_eq!(count, 2);
}

#[test]
fn count_buttons_stay_between_once_and_the_most() {
    let mut count = 3;
    assert!(super::press_count("more", &mut count, 4));
    assert_eq!(count, 4);
    assert!(super::press_count("more", &mut count, 4));
    assert_eq!(count, 4);
    assert!(super::press_count("fewest", &mut count, 4));
    assert!(super::press_count("fewer", &mut count, 4));
    assert_eq!(count, 1);
    assert!(super::press_count("most", &mut count, 4));
    assert_eq!(count, 4);
    assert!(!super::press_count("start", &mut count, 4));
}

#[test]
fn the_fill_goes_from_black_to_the_product() {
    let product = bevy::prelude::Color::srgb(0.0, 0.0, 1.0);
    let colour = |done: f32| super::run::stage_colour(done, product).to_srgba();
    assert_eq!(colour(0.0), bevy::prelude::Color::BLACK.to_srgba());
    let white = colour(1.0 / 3.0);
    assert!(white.red > 0.99 && white.blue > 0.99);
    assert_eq!(colour(1.0), product.to_srgba());
}
