//! The markup the crafting panels share, as macros giving string literals
//! for `concat!` inside a panel's own `html!`, so each panel keeps its own
//! form (and so its own ids: several can be open at once) while the pieces
//! are written once. Every id a piece holds is fixed; the helpers in this
//! module (`tabs.rs`, `book.rs`, `name_box.rs`) find them by the form.

/// The tab bar: the design tab first, the book tab second (ids `tabs`; the
/// pages `design_page` and `book_page`, shown one at a time by `show_tab`).
#[macro_export]
macro_rules! craft_tabs {
    ($design:literal, $book:literal) => {
        concat!(
            r#"<tab-bar id="tabs"><option>"#,
            $design,
            r#"</option><option>"#,
            $book,
            r#"</option></tab-bar>"#
        )
    };
}

/// The Name box (`name_box`): the player's own name, empty for the
/// automatic one, shown in grey as its placeholder (`show_name_box`).
#[macro_export]
macro_rules! craft_name_box {
    () => {
        r#"<span id="name_row" class="labelled" nowrap><label for="name_box">Name</label><input id="name_box" type="text" maxlength="40"/></span>"#
    };
}

/// The column of buttons on the right, `$inner` its buttons and, under them,
/// the picture of what is made (`side`).
#[macro_export]
macro_rules! craft_side {
    ($inner:expr) => {
        concat!(
            r#"<div id="side" width="150" class="tight">"#,
            $inner,
            r#"</div>"#
        )
    };
}

/// A whole book tab as a form of its own, built into the panel's
/// `book_page` with `dom::document_in`: a word on it, "empty" words, the
/// list (`book`, a copy of `book_row` each: picture, name, about, the
/// favourite star, the load button, Remove) and Remove's question
/// (`asking`). `$picture` is the `object`'s type (`ability`, `item`).
#[macro_export]
macro_rules! craft_book {
    ($form:literal, $words:literal, $empty:literal, $removing:literal, $picture:literal, $load:literal) => {
        concat!(
            r#"<form id=""#,
            $form,
            r#""><div><p class="faint" width="560">"#,
            $words,
            r#"</p><p id="book_empty" class="faint" hidden>"#,
            $empty,
            r#"</p><scroll id="book_scroll" max-height="440"><table id="book" class="striped" cellpadding="4"/></scroll></div>"#,
            r#"<dialog id="asking" title=""#,
            $removing,
            r#"" depth="1" hidden><p id="question" class="medium" width="360"/><footer><button id="really_remove" class="danger">Remove</button><button id="keep">Keep</button></footer></dialog>"#,
            r#"<template id="book_row"><tr><td><object id="picture" type=""#,
            $picture,
            r#""/></td><td fills><p id="name"/><p id="about" class="faint"/></td>"#,
            r#"<td><button id="favourite" class="small" title="Favourite"><img src="icon:delapouite/round-star"/></button></td>"#,
            r#"<td><button id="load" class="main">"#,
            $load,
            r#"</button></td><td><button id="remove">Remove</button></td></tr></template></form>"#
        )
    };
}
