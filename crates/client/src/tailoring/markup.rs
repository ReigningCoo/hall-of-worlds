//! The Tailoring panel as markup, from `craft_panel`'s pieces: a moving
//! panel with two tabs. Tailoring (`design_page`): the six tools along the
//! top, the row of steps under it (both canvases `rows` fills), the Cards'
//! carding or combing and the loom's weave, pattern and cloth while those
//! tools are on the row, what the design takes and the beyond-skill note,
//! and on the right Start, the count with its buttons, Clear, the product's
//! frame and what one run makes. Designs (`book_page`): the designs tab's
//! own form goes in it (`designs`, `craft_panel::craft_designs!`).

use crate::dom::Template;
use crate::{craft_run_buttons, craft_side, craft_tabs, craft_worker, html};

pub(super) static TAILORING: Template = html!(
    "tailoring",
    concat!(
        r#"<form id="tailoring"><panel id="panel" title="Tailoring" moveable left="46" top="22">"#,
        craft_tabs!("Tailoring", "Designs"),
        r#"<div id="design_page">
    <p id="words" class="faint" width="700"/>
    <canvas id="tools"/>
    <hr/>
    <span id="body" nowrap valign="top">
      <div id="left" width="480">
        <p id="where" class="faint" width="480"/>
        <canvas id="steps"/>
        <span id="cards_row" nowrap valign="middle" hidden>
          <p>The Cards</p>
          <select id="combed" width="120"><option>Card</option><option>Comb</option></select>
        </span>
        <span id="loom_row" nowrap valign="middle" hidden>
          <p>The loom</p>
          <select id="weave" width="100"><option>Plain</option><option>Twill</option><option>Velvet</option><option>Brocade</option><option>Damask</option></select>
          <select id="pattern" width="100"><option>No pattern</option><option>Striped</option><option>Checked</option><option>Tartan</option></select>
          <select id="cloth" width="90"><option>Cloth</option><option>Lawn</option><option>Net</option></select>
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
    reorder them, or off the row to take them out. Drag fibre, thread or cloth from the \
    Inventory into the boxes to card, spin, weave, dye or full it; or use a design from \
    the Designs tab and put in cloth and thread to cut it out and sew it. Bottles of Dye, \
    water or a potion go in for the Vat.";

/// Under the tools at a Spinning Wheel.
pub(super) const AT_WHEEL: &str = "At a Spinning Wheel: its tools are used first, its \
    own wheel spins with no Spindle (three times as fast and a grade finer), and work here \
    is 10% better.";

/// Under the tools at a Loom.
pub(super) const AT_LOOM: &str = "At a Loom: it weaves with no Band Loom of your own, \
    wide cloth, and velvet, brocade and damask; work here is 10% better.";

/// Under the tools at a Tailor's Table.
pub(super) const AT_TABLE: &str = "At a Tailor's Table: its tools are used first, and \
    work here is 10% better.";

/// Under the tools in a town.
pub(super) const IN_TOWN: &str = "In a town: its tailor lends every tool at Common, a \
    Loom, a Spinning Wheel and a hearth for the Vat, and work here is 10% better.";

/// Under the tools anywhere else.
pub(super) const AWAY: &str = "Away from a bench: only the tools you carry, narrow bands \
    on the Band Loom, and a Vat heated only facing a lit fire.";
