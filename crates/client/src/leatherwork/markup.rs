//! The Leatherwork panel as markup, from `craft_panel`'s pieces: a moving
//! panel with two tabs. Work (`design_page`): the four tools and the Vat
//! along the top, the row of steps under it (both canvases `rows` fills),
//! what Ash makes while tanning, what the template takes and the
//! beyond-skill note, the Vat's hides with Take out, and on the right
//! Start, the count with its buttons, Clear, the product's frame and what
//! one run makes. Templates (`book_page`): the designs tab's own form goes
//! in it (`templates`, `craft_panel::craft_designs!`).

use crate::dom::Template;
use crate::{craft_run_buttons, craft_side, craft_tabs, craft_worker, html};

pub(super) static LEATHERWORK: Template = html!(
    "leatherwork",
    concat!(
        r#"<form id="leatherwork"><panel id="panel" title="Leatherwork" moveable left="46" top="22">"#,
        craft_tabs!("Work", "Templates"),
        r#"<div id="design_page">
    <p id="words" class="faint" width="700"/>
    <canvas id="tools"/>
    <hr/>
    <span id="body" nowrap valign="top">
      <div id="left" width="480">
        <p id="where" class="faint" width="480"/>
        <canvas id="steps"/>
        <span id="ash_row" nowrap valign="middle" hidden>
          <p>Ash makes</p>
          <select id="ash" width="140"><option>Rawhide</option><option>Parchment</option></select>
        </span>
        <p id="needs" class="faint" width="480"/>
        <p id="beyond" width="480"/>
        <div id="vat_box" hidden>
          <p class="medium">In the Vat</p>
          <p id="vat" width="480"/>
          <button id="take" title="Take every ready hide out, as leather">Take out</button>
        </div>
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

/// The words along the top.
pub(super) const WORDS: &str = "Drag a tool down to add it, or click it; drag steps to \
    reorder them, or off the row to take them out. Use a template from the Templates tab, \
    then drag leather, thread or a sinew, buckles, rivets and bottles from the Inventory \
    into the boxes under the steps. To tan, put the Vat alone on the row with a hide and \
    what tans it.";

/// Under the tools at a Leatherworker's Bench.
pub(super) const AT_BENCH: &str = "At a Leatherworker's Bench: its tools are used first, \
    and work here is 10% better.";

/// Under the tools at a Tannery.
pub(super) const AT_TANNERY: &str = "At a Tannery: put the Vat on the row to tan a hide; \
    make things with the tools you carry.";

/// Under the tools in a town.
pub(super) const IN_TOWN: &str = "In a town: its leatherworker lends every tool at Common \
    and the Vat of a Tannery, and work here is 10% better.";

/// Under the tools anywhere else.
pub(super) const AWAY: &str = "Away from a bench: only the tools you carry, and no Vat to \
    tan in.";
