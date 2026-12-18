//! The Alchemy panel as markup, from `craft_panel`'s pieces: a moving panel
//! with two tabs. Mix (`design_page`): every apparatus along the top, the
//! process row under it (both canvases `rows` fills), the Name box, and on
//! the right Start, the count with its buttons, Clear, Write (into the
//! Codex), the product's frame and what it would make. Codex (`book_page`):
//! the book's own form goes in it (`codex`, `craft_panel::craft_book!`).

use crate::dom::Template;
use crate::{craft_name_box, craft_run_buttons, craft_side, craft_tabs, craft_worker, html};

pub(super) static ALCHEMY: Template = html!(
    "alchemy",
    concat!(
        r#"<form id="alchemy"><panel id="panel" title="Alchemy" moveable left="46" top="22">"#,
        craft_tabs!("Mix", "Codex"),
        r#"<div id="design_page">
    <p id="words" class="faint" width="700"/>
    <canvas id="apparatus"/>
    <hr/>
    <span id="body" nowrap valign="top">
      <div id="left" width="480">
        <p id="steps"/>
        <p id="at_bench" class="faint" hidden/>
        <canvas id="process"/>"#,
        craft_name_box!(),
        r#"<p id="written" class="faint" width="480"/>
      </div>"#,
        craft_side!(
            "220",
            concat!(
                craft_worker!(),
                craft_run_buttons!(),
                r#"<button id="write" title="Write it into your Codex, under the name in the Name box">Write</button>
        <span nowrap valign="middle">
          <object-slot id="product"/>
          <p id="product_name" width="170"/>
        </span>
        <p id="chance"/>
        <p id="effects" width="220"/>"#
            )
        ),
        r#"</span>
  </div>
  <div id="book_page" width="700" hidden/>
</panel></form>"#
    )
);

/// The words along the top.
pub(super) const WORDS: &str = "Drag an apparatus down to add a step, or click it; drag \
    steps to reorder them, or off the row to take them out. Drag herbs, oils and \
    liquids from the Inventory into the boxes under each step; click one to take \
    it out, or drag it to another box. Write puts the process in your Codex, to make     again from whatever you carry.";

/// Under the steps while at an Alchemy Bench (`common::BenchHere`).
pub(super) const AT_BENCH: &str = "At the Alchemy Bench: its apparatus are used \
    first, and work using any of them is 10% purer.";

/// Under the top row when no apparatus is known.
pub(super) const NONE_KNOWN: &str = "No apparatus is known yet: pick up a Mortar and \
    Pestle or a Retort to learn its use.";
