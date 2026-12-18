//! The Glassblowing panel as markup, from `craft_panel`'s pieces: a moving
//! panel with two tabs. Glassblowing (`design_page`): the five tools along
//! the top, the row of steps under it (both canvases `rows` fills), the
//! Mould switch while blowing, what the form takes and the beyond-skill
//! note, and on the right Start, the count with its buttons, Clear, the
//! product's frame and what one run makes. Forms (`book_page`): the designs
//! tab's own form goes in it (`glass_forms`, `craft_panel::craft_designs!`).

use crate::dom::Template;
use crate::{craft_run_buttons, craft_side, craft_tabs, craft_worker, html};

pub(super) static GLASSBLOWING: Template = html!(
    "glassblowing",
    concat!(
        r#"<form id="glassblowing"><panel id="panel" title="Glassblowing" moveable left="46" top="22">"#,
        craft_tabs!("Glassblowing", "Forms"),
        r#"<div id="design_page">
    <p id="words" class="faint" width="700"/>
    <canvas id="tools"/>
    <hr/>
    <span id="body" nowrap valign="top">
      <div id="left" width="480">
        <p id="where" class="faint" width="480"/>
        <canvas id="steps"/>
        <span id="mould_row" nowrap valign="middle" hidden>
          <input id="mould" type="checkbox" label="Blown into a mould (no Jacks, a step plainer)"/>
        </span>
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

/// The words along the top.
pub(super) const WORDS: &str = "Drag a tool down to add it, or click it; drag steps to \
    reorder them, or off the row to take them out. To melt glass, put the Glass Pot alone \
    on the row with Sand, a flux (Ash, Soda or a Lead ingot), Lime, cullet and a colourant \
    from the Inventory in its boxes. To blow, use a form from the Forms tab and put a piece \
    of glass in a box.";

/// Under the tools at a lit Glass Furnace.
pub(super) const AT_FURNACE: &str = "At a lit Glass Furnace: its tools are used first, its \
    Lehr anneals, and work here is better.";

/// Under the tools at a Glass Furnace not lit.
pub(super) const COLD_FURNACE: &str = "At a Glass Furnace, but it isn't lit: light it with \
    Make Campfire and feed it kindling.";

/// Under the tools in a town.
pub(super) const IN_TOWN: &str = "In a town: its Glassworks lends every tool at Common and \
    its lit furnace with the Lehr.";

/// Under the tools anywhere else.
pub(super) const AWAY: &str = "Away from a Glass Furnace: glass is only worked at a lit \
    one, or in a town with a Glassworks.";
