//! The Smithing panel as markup, from `craft_panel`'s pieces: a moving
//! panel with two tabs. Smithing (`design_page`): every step's tool along
//! the top, the row of steps under it (both canvases `rows` fills), the
//! folds while two ingots are welded, what the pattern takes and the
//! beyond-skill note, and on the right Start, the count with its buttons,
//! Clear, the product's frame and what one run makes. Patterns
//! (`book_page`): the designs tab's own form goes in it (`patterns`,
//! `craft_panel::craft_designs!`).

use crate::dom::Template;
use crate::{craft_run_buttons, craft_side, craft_tabs, craft_worker, html};

pub(super) static SMITHING: Template = html!(
    "smithing",
    concat!(
        r#"<form id="smithing"><panel id="panel" title="Smithing" moveable left="46" top="22">"#,
        craft_tabs!("Smithing", "Patterns"),
        r#"<div id="design_page">
    <p id="words" class="faint" width="700"/>
    <canvas id="tools"/>
    <hr/>
    <span id="body" nowrap valign="top">
      <div id="left" width="480">
        <p id="where" class="faint" width="480"/>
        <canvas id="steps"/>
        <span id="folds_row" nowrap valign="middle" hidden>
          <p>Folds</p>
          <select id="folds" width="100"><option>1</option><option>2</option><option>4</option><option>6</option><option>8</option><option>10</option><option>15</option><option>20</option><option>30</option></select>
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
pub(super) const WORDS: &str = "Drag a step down to add it, or click it; drag steps to \
    reorder them, or off the row to take them out. Drag ingots, blanks, kindling and a \
    bottle to quench in from the Inventory into the boxes under the steps. Use a pattern \
    from the Patterns tab to shape an ingot into its blank, or to finish the blank. With \
    no pattern, Weld and fold two ingots into one, or Found to melt them into an alloy.";

/// Under the tools at a lit Forge.
pub(super) const AT_FORGE: &str = "At a lit Forge: its anvil, slack tub and grindstone are \
    used first, hot steps work, and work here is 10% better.";

/// Under the tools at a Forge not lit.
pub(super) const COLD_FORGE: &str = "At a Forge that isn't lit: light it with kindling \
    (Make Campfire) for the hot steps.";

/// Under the tools in a town.
pub(super) const IN_TOWN: &str = "In a town: its forge is lit and lends an anvil, a slack \
    tub and a grindstone; bring a smith's hammer, tongs and the rest.";

/// Under the tools anywhere else.
pub(super) const AWAY: &str = "Away from a forge: only cold steps (Raise, Draw, Weave mail, \
    Sharpen, Finish, Fit) work, with the tools you carry.";
