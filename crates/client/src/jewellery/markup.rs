//! The Jewellery panel as markup, from `craft_panel`'s pieces: a moving
//! panel with two tabs. Make (`design_page`): the eight tools along the
//! top, the two rows of steps under it (both canvases `rows` fills), the
//! Lap's cut while the Lap is on the rows, what the design takes and the
//! beyond-skill note, and on the right Start, the count with its buttons,
//! Clear, the product's frame and what one run makes. Designs
//! (`book_page`): the designs tab's own form goes in it (`designs`,
//! `craft_panel::craft_designs!`).

use crate::dom::Template;
use crate::{craft_run_buttons, craft_side, craft_tabs, craft_worker, html};

pub(super) static JEWELLERY: Template = html!(
    "jewellery",
    concat!(
        r#"<form id="jewellery"><panel id="panel" title="Jewellery" moveable left="46" top="22">"#,
        craft_tabs!("Make", "Designs"),
        r#"<div id="design_page">
    <p id="words" class="faint" width="700"/>
    <canvas id="tools"/>
    <hr/>
    <span id="body" nowrap valign="top">
      <div id="left" width="480">
        <p id="where" class="faint" width="480"/>
        <canvas id="steps"/>
        <span id="lap_row" nowrap valign="middle" hidden>
          <p>The Lap cuts</p>
          <select id="cut" width="130"><option>Cabochon</option><option>Cushion</option><option>Emerald</option><option>Oval</option><option>Pear</option><option>Princess</option><option>Round</option><option>Trillion</option></select>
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
pub(super) const WORDS: &str = "Drag a tool down into the top or bottom row, or click it \
    to add it to the top; drag steps to move them, or off the rows to take them out; click \
    a Blowpipe or Pliers step to join both rows. Use a design from the Designs tab and drag \
    an ingot or a blank into a row's first step to make a ring or necklace, cut stones into \
    a Burnisher's boxes to set them. Without a design, a rough gem and an abrasive at the \
    Lap cut it, and a ring or necklace before a lone Burnisher has its stones reset.";

/// Under the tools at a Jeweller's Bench.
pub(super) const AT_BENCH: &str = "At a Jeweller's Bench: its tools are used first, its \
    furnace (lit with Make Campfire, fed with kindling) heats the Crucible and Blowpipe, and \
    work here is 10% better.";

/// Under the tools at a Lapidary Wheel.
pub(super) const AT_WHEEL: &str = "At a Lapidary Wheel: its Lap cuts gems with an abrasive \
    carried or in its storage, and work here is 10% better.";

/// Under the tools at a Forge.
pub(super) const AT_FORGE: &str = "At a Forge: its fire heats the Crucible and Blowpipe \
    while lit; only the tools you carry.";

/// Under the tools in a town.
pub(super) const IN_TOWN: &str = "In a town: its jeweller lends every tool at Common and an \
    always lit furnace, its gem cutter a Lapidary Wheel, and work here is 10% better.";

/// Under the tools anywhere else.
pub(super) const AWAY: &str = "Away from a bench: only the tools you carry, no furnace for \
    the Crucible, and a flame for the Blowpipe only facing a lit fire.";
