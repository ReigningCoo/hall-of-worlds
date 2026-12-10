//! The tab's markup: a scroll area of nested accordions, a row per known skill
//! (`dom`'s `details`), each copied from one of two templates: `branch`, for a
//! skill with known skills under it (a body to open, so a chevron), and
//! `leaf`, with nothing to open (a space where the chevron would be, so the
//! values line up).

use crate::dom::Template;
use crate::html;

/// The form its ids are in.
pub(super) const FORM: &str = "skills";

pub(super) static SKILLS: Template = html!(
    "skills",
    r#"
<form id="skills">
  <p id="empty" class="faint" hidden>Nothing learned yet: skills are learned by doing.</p>
  <!-- The Character panel fits its pages: the same size however many rows are open. -->
  <scroll id="scroll" width="640" height="480" scrollbars="always"><div id="list"/></scroll>
  <template id="branch">
    <details id="row">
      <summary id="summary">
        <canvas id="icon" width="32" height="32"/>
        <span id="name" fills>.</span>
        <span id="value">.</span>
      </summary>
      <div id="kids"/>
    </details>
  </template>
  <template id="leaf">
    <details id="row">
      <summary id="summary">
        <canvas id="icon" width="32" height="32"/>
        <span id="name" fills>.</span>
        <span id="value">.</span>
        <span width="12"/>
      </summary>
    </details>
  </template>
</form>
"#
);

#[cfg(test)]
mod tests;
