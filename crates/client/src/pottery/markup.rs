//! The Pottery panel as markup, from `craft_panel`'s pieces: a moving panel
//! with two tabs. Pottery (`design_page`): the five tools along the top,
//! the row of steps under it (both canvases `rows` fills), where the player
//! works, what the form takes and the beyond-skill note, and on the right
//! Start, the count with its buttons, Clear, the product's frame and what
//! one run makes. Forms (`book_page`): the designs tab's own form goes in
//! it (`pot_forms`, `craft_panel::craft_designs!`). The words set by code are
//! the language files' (`pottery.ftl`).

use crate::dom::Template;
use crate::{craft_run_buttons, craft_side, craft_tabs, craft_worker, html};

pub(super) static POTTERY: Template = html!(
    "pottery",
    concat!(
        r#"<form id="pottery"><panel id="panel" title="Pottery" moveable left="46" top="22">"#,
        craft_tabs!("Pottery", "Forms"),
        r#"<div id="design_page">
    <p id="words" class="faint" width="700"/>
    <canvas id="tools"/>
    <hr/>
    <span id="body" nowrap valign="top">
      <div id="left" width="480">
        <p id="where" class="faint" width="480"/>
        <canvas id="steps"/>
        <p id="needs" class="faint" width="480"/>
        <p id="beyond" width="480"/>
      </div>"#,
        craft_side!(
            "220",
            concat!(
                craft_worker!(),
                craft_run_buttons!(),
                r#"<span nowrap valign="middle">
          <object-slot id="product"/>
          <p id="product_name" width="170"/>
        </span>
        <p id="chance"/>"#
            )
        ),
        r#"</span>
  </div>
  <div id="book_page" width="700" hidden/>
</panel></form>"#
    )
);
