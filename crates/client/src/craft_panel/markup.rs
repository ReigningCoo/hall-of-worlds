//! The markup the crafting panels share, as macros giving string literals
//! for `concat!` inside a panel's own `html!`, so each panel keeps its own
//! form (and so its own ids: several can be open at once) while the pieces
//! are written once. Every id a piece holds is fixed; the helpers in this
//! module (`tabs.rs`, `book.rs`, `name_box.rs`) find them by the form.

/// The tab bar: the design tab first, the book tab second (ids `tabs`; the
/// pages `design_page` and `book_page`, shown one at a time by `show_tab`).
/// With one word, the design tab alone (a craft with no book tab yet).
#[macro_export]
macro_rules! craft_tabs {
    ($design:literal) => {
        concat!(
            r#"<tab-bar id="tabs"><option>"#,
            $design,
            r#"</option></tab-bar>"#
        )
    };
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
/// the picture of what is made (`side`), 150 wide or `$width`.
#[macro_export]
macro_rules! craft_side {
    ($inner:expr) => {
        $crate::craft_side!("150", $inner)
    };
    ($width:literal, $inner:expr) => {
        concat!(
            r#"<div id="side" width=""#,
            $width,
            r#"" class="tight">"#,
            $inner,
            r#"</div>"#
        )
    };
}

/// Start (Stop while running), the count with its buttons (`fewest`,
/// `fewer`, `count`, `more`, `most`) and Clear, for a side column
/// (`side::show_buttons`, `side::press_count`).
#[macro_export]
macro_rules! craft_run_buttons {
    () => {
        concat!(
            r#"<button id="start" class="main">Start</button>"#,
            r#"<span nowrap valign="middle"><button id="fewest" title="Once">|&lt;</button>"#,
            r#"<button id="fewer" title="One fewer">&lt;</button>"#,
            r#"<p id="count" width="36" align="center">1</p>"#,
            r#"<button id="more" title="One more">&gt;</button>"#,
            r#"<button id="most" title="As many as the ingredients allow">&gt;|</button></span>"#,
            r#"<button id="clear" title="Take every step and ingredient out">Clear</button>"#
        )
    };
}

/// A whole book tab as a form of its own, built into the panel's
/// `book_page` with `dom::document_in`: a word on it, "empty" words, the
/// list (`book`, a copy of `book_row` each: picture, name (or `hand`, the
/// player's own in ink), about, a warning, the favourite star, perhaps an
/// `open` button (`$open`: Read), the load button, Remove) and Remove's
/// question (`asking`). `$picture` is the `object`'s type (`ability`, `item`).
#[macro_export]
macro_rules! craft_book {
    ($form:literal, $words:literal, $empty:literal, $removing:literal, $picture:literal, $load:literal $(, $open:literal)?) => {
        $crate::craft_book!(@top "", "", $form, $words, $empty, $removing, $picture, $load $(, $open)?)
    };
    (@top $top:expr, $sized:literal, $form:literal, $words:literal, $empty:literal, $removing:literal, $picture:literal, $load:literal $(, $open:literal)?) => {
        concat!(
            r#"<form id=""#,
            $form,
            r#""><div>"#,
            $top,
            r#"<p class="faint" width="560">"#,
            $words,
            r#"</p><p id="book_empty" class="faint" hidden>"#,
            $empty,
            r#"</p><scroll id="book_scroll" max-height="440"><table id="book" class="striped" cellpadding="4"/></scroll></div>"#,
            r#"<dialog id="asking" title=""#,
            $removing,
            r#"" depth="1" hidden><p id="question" class="medium" width="360"/><footer><button id="really_remove" class="danger">Remove</button><button id="keep">Keep</button></footer></dialog>"#,
            r#"<template id="book_row"><tr><td><object id="picture" type=""#,
            $picture,
            r#"""#,
            $sized,
            r#"/></td><td fills><p id="name"/><p id="hand" class="hand" hidden/><p id="about" class="faint"/><p id="warning" class="warning" hidden/></td>"#,
            r#"<td><button id="favourite" class="small" title="Favourite"><img src="icon:delapouite/round-star"/></button></td>"#,
            $(r#"<td><button id="open">"#, $open, r#"</button></td>"#,)?
            r#"<td><button id="load" class="main">"#,
            $load,
            r#"</button></td><td><button id="remove">Remove</button></td></tr></template></form>"#
        )
    };
}

/// Writing a draft (crafting foundations PR 3, `draft_writer.rs`): its
/// heading (`draft_heading`, "Write a draft" unless a craft words it as its
/// own), the kind (`draft_kind`), its size (`draft_size`), a dropdown for each option
/// (`draft_<option>`, hidden until the kind takes it), the kind's own
/// options (`draft_extra_0` to `_7`, `draft_extras.rs`: a garment's cut and
/// stitching, a part's design, footwear's shape, mail's links), the Name box and
/// Write (`write`).
#[macro_export]
macro_rules! craft_draft_writer {
    () => {
        concat!(
            r#"<div id="draft_writer"><p id="draft_heading" class="medium">Write a draft</p>"#,
            r#"<span nowrap valign="middle"><select id="draft_kind" width="220" searchable><option>Kind</option></select>"#,
            r#"<select id="draft_size" width="170" hidden><option>Whoever wears it</option></select></span>"#,
            r#"<div width="560"><select id="draft_ammo" width="170" hidden><option>Any</option></select><select id="draft_cask_size" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_vessel" width="170" hidden><option>Any</option></select><select id="draft_style" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_construction" width="170" hidden><option>Any</option></select><select id="draft_material" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_finish" width="170" hidden><option>Any</option></select><select id="draft_dye" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_settings" width="170" hidden><option>Any</option></select><select id="draft_gem_material" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_gem_cut" width="170" hidden><option>Any</option></select><select id="draft_limits" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_liquid" width="170" hidden><option>Any</option></select><select id="draft_effects" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_profile" width="170" hidden><option>Any</option></select><select id="draft_band_width" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_surface" width="170" hidden><option>Any</option></select><select id="draft_strand" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_ornament" width="170" hidden><option>Any</option></select><select id="draft_length" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_thickness" width="170" hidden><option>Any</option></select><select id="draft_chain_link" width="170" hidden><option>Any</option></select>"#,
            r#"<select id="draft_torc_ends" width="170" hidden><option>Any</option></select></div>"#,
            r#"<div width="560"><select id="draft_extra_0" width="270" hidden><option>Any</option></select><select id="draft_extra_1" width="270" hidden><option>Any</option></select>"#,
            r#"<select id="draft_extra_2" width="270" hidden><option>Any</option></select><select id="draft_extra_3" width="270" hidden><option>Any</option></select>"#,
            r#"<select id="draft_extra_4" width="270" hidden><option>Any</option></select><select id="draft_extra_5" width="270" hidden><option>Any</option></select>"#,
            r#"<select id="draft_extra_6" width="270" hidden><option>Any</option></select><select id="draft_extra_7" width="270" hidden><option>Any</option></select></div>"#,
            r#"<span nowrap valign="middle">"#,
            $crate::craft_name_box!(),
            r#"<button id="write" class="main">Write</button></span><hr/></div>"#
        )
    };
}

/// A designs tab (crafting foundations PR 3): `craft_book!` with the draft
/// writer on top, its words given by each craft (owner: each names its
/// page fittingly, as Cooking's "Recipes"): a word on it, "empty" words,
/// the load button's (Use). Its pictures are items, fitted in 64 pixels
/// (a longsword's is 8 cells long).
#[macro_export]
macro_rules! craft_designs {
    ($form:literal, $words:literal, $empty:literal, $load:literal) => {
        $crate::craft_book!(@top $crate::craft_draft_writer!(), r#" width="64" height="64""#, $form, $words, $empty, "Remove draft", "item", $load)
    };
}

/// The Worker dropdown (companions' home plan PR 11): `worker`, the player
/// ("You") or one of their hirelings, filled by `Workers::show`.
#[macro_export]
macro_rules! craft_worker {
    () => {
        concat!(
            r#"<span nowrap valign="middle"><p class="faint">Worker</p>"#,
            r#"<select id="worker" width="170" title="Who does the work. A hireling uses what is in their own pack, never what is in yours."><option value="you">You</option></select></span>"#
        )
    };
}
