//! The Woodwork panel as markup, from `craft_panel`'s pieces: a moving
//! panel with two tabs. Woodwork (`design_page`): every tool along the top,
//! the row of steps under it (both canvases `rows` fills), what a Froe
//! rives into and a cask's toast when they matter, and on the right Start,
//! the count with its buttons, Clear, the product's frame and what one run
//! makes. Plans (`book_page`): the designs tab's own form goes in it
//! (`plans`, `craft_panel::craft_designs!`).

use crate::dom::Template;
use crate::{craft_run_buttons, craft_side, craft_tabs, craft_worker, html};

pub(super) static WOODWORK: Template = html!(
    "woodwork",
    concat!(
        r#"<form id="woodwork"><panel id="panel" title="Woodwork" moveable left="46" top="22">"#,
        craft_tabs!("Woodwork", "Plans"),
        r#"<div id="design_page">
    <p id="words" class="faint" width="700"/>
    <canvas id="tools"/>
    <hr/>
    <span id="body" nowrap valign="top">
      <div id="left" width="480">
        <p id="where" class="faint"/>
        <canvas id="steps"/>
        <span id="rive_row" nowrap valign="middle" hidden>
          <p>Rive into</p>
          <select id="rive_into" width="140"><option>Staves</option><option>Billets</option></select>
        </span>
        <span id="toast_row" nowrap valign="middle" hidden>
          <p>Toast</p>
          <select id="toast" width="140"><option>Untoasted</option><option>Light</option><option>Medium</option><option>Heavy</option></select>
        </span>
        <p id="needs" class="faint" width="480"/>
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
pub(super) const WORDS: &str = "Drag a tool down to add a step, or click it; drag steps \
    to reorder them, or off the row to take them out. Drag logs and wood from the \
    Inventory or the ground into the boxes under the steps, and oil or a potion to \
    finish. With no plan, one Saw, Froe or Drawknife processes a log or piece; Use a \
    plan from the Plans tab to make it.";

/// Under the tools while at a Workbench, real or a town's.
pub(super) const AT_BENCH: &str = "At a Workbench: its tools are used first, its Lathe \
    turns, and work here is 10% better.";

/// Under the tools at a lit fire, not at a Workbench.
pub(super) const AT_FIRE: &str = "At a lit fire: the Mallet bends staves, hardens points \
    and toasts casks. Away from a Workbench, the best you can make is Rare.";

/// Under the tools anywhere else.
pub(super) const AWAY: &str = "Away from a Workbench and a fire: the best you can make \
    is Rare, and nothing is bent or toasted.";
