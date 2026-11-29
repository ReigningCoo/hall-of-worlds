//! The Magic panel as markup, from `craft_panel`'s pieces: a moving panel
//! with two tabs. Design: the tools along the top (canvas `pieces`), the
//! filters' toggles (`filters`) over the steps (`steps`), the Name box, what
//! it costs and what is wrong; on the right Save, Replace, Cast and Clear
//! with the spell's picture under them. Grimoire: the spellbook, a page
//! `abilities` fills (`book_page`, marked `common::SpellsPage`).

use crate::dom::Template;
use crate::{craft_name_box, craft_side, craft_tabs, html};

pub(super) static SPELL_DESIGN: Template = html!(
    "spell_design",
    concat!(
        r#"<form id="spell_design"><panel id="panel" title="Magic" moveable left="700" top="22">"#,
        craft_tabs!("Design", "Grimoire"),
        r#"<div id="design_page">
    <p id="words" class="faint" width="760"/>
    <canvas id="pieces"/>
    <hr/>
    <span nowrap valign="top">
      <div width="600">
        <canvas id="filters"/>
        <canvas id="steps"/>"#,
        craft_name_box!(),
        r#"<p id="cost"/>
        <p id="problem" width="600"/>
      </div>"#,
        craft_side!(
            r#"<button id="save" class="main">Save</button>
        <button id="replace" hidden>Replace</button>
        <button id="cast">Cast</button>
        <button id="clear">Clear</button>
        <object id="preview" type="ability" for="spell_design.preview"/>"#
        ),
        r#"</span>
  </div>
  <canvas id="book_page" hidden/>
</panel></form>"#
    )
);

/// The words along the top.
pub(super) const WORDS: &str = "Click a where or an effect, or drag it down, to add it to the \
    spell. A step holds wheres or effects, never both; Self, Friend and Enemy go on a first \
    where. To use one more than once, add it again. Drag a where onto a where step to merge it, \
    leading on from the one above. Drag steps, wheres and effects to move them, or off the row \
    (or right-click them) to take them out.";
