//! A bar as markup: one document each, placed by its row's `top`.

use bevy::prelude::*;
use shared::id::Id;

use crate::dom::{DocumentOf, Template, document, top_strip};
use crate::html;
use crate::widgets::UiId;

/// The form the bars' ids are in, one document each (`progress#<id>/bar`).
pub(super) const FORM: &str = "progress";

/// Where the first bar's top is: under the bar of timed effects (12 down,
/// an action bar slot tall), where `notices` was.
pub(super) const TOP: f32 = 72.0;
/// A bar's height, and from one bar's top to the next's.
pub(super) const HEIGHT: f32 = 24.0;
pub(super) const STRIDE: f32 = HEIGHT + 6.0;
/// Left below the last bar, before what goes under it (`notices`).
pub(super) const BELOW: f32 = 6.0;

/// One bar, its words over it, in a row across the window. It takes no
/// pointer (`inert`), by mouse or finger, so the map under it still does.
pub(super) static PROGRESS: Template = html!(
    "progress",
    r#"
<form id="progress">
  <div id="row" top="72" left="0" right="0" align="center" inert hidden>
    <progress id="bar" value="0" max="1" width="280" height="24"/>
  </div>
</form>
"#
);

/// A bar's id of `name` (`row`, `bar`), as `Dom` takes it.
pub(super) fn id_of(bar: Id, name: &'static str) -> String {
    UiId::of(FORM, bar, name).to_string()
}

/// Spawns a bar's document; it shows once placed (`show_bars`).
pub(super) fn spawn_bar(commands: &mut Commands, id: Id) -> Entity {
    // Laid out from the top of the window, as wide as it.
    let mut bar = commands.spawn((document(&PROGRESS), DocumentOf(id)));
    bar.insert(top_strip()).id()
}
