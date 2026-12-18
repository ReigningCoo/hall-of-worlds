//! The Cooking panel as markup, from `craft_panel`'s pieces: a moving panel
//! with two tabs. Cook (`design_page`): the tools along the top, the grid of
//! rows under it (canvases `grid` fills), the beyond-skill note, the kitchen
//! in words, and on the right the Worker (`craft_panel::Workers`), Start, the count with its buttons, Clear, the
//! culture's space, the product's frame and what one run would make.
//! Recipes (`book_page`): the recipe book's own form goes in it
//! (`recipes`, `craft_panel::craft_book!`).

use crate::dom::Template;
use crate::{craft_run_buttons, craft_side, craft_tabs, craft_worker, html};

pub(super) static COOKING: Template = html!(
    "cooking",
    concat!(
        r#"<form id="cooking"><panel id="panel" title="Cooking" moveable left="46" top="22">"#,
        craft_tabs!("Cook", "Recipes"),
        r#"<div id="design_page">
      <p id="words" class="faint" width="760"/>
      <canvas id="tools"/>
      <hr/>
      <span id="body" nowrap valign="top">
        <div id="left" width="520">
          <p id="steps"/>
          <canvas id="grid"/>
          <p id="beyond" class="warning" width="500" hidden/>
          <p id="kitchen" class="faint" width="500"/>
        </div>"#,
        craft_side!(
            "240",
            concat!(
                craft_worker!(),
                craft_run_buttons!(),
                r#"<span nowrap valign="middle">
            <canvas id="culture_space"/>
            <p class="faint" width="190">Culture, for what ferments</p>
          </span>
          <span nowrap valign="middle">
            <object-slot id="product"/>
            <p id="product_name" width="190"/>
          </span>
          <p id="chance"/>
          <p id="about" width="240"/>"#
            )
        ),
        r#"</span>
    </div>
    <div id="book_page" width="760" hidden/>
  </panel>
</form>"#
    )
);

/// The words along the top.
pub(super) const WORDS: &str = "Drag a tool down onto a place in a row, or click it to add \
    it to the top row; drag steps to move them, or off the grid to take them out; click a \
    step to join both rows there. Drag foods, water, milk and honey from the Inventory into \
    the boxes under each step (again for one more); click one to take it out, or drag it \
    to another box.";
