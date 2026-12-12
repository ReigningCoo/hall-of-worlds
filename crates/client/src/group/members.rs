//! Members down the left (groups plan PR 3): the document they are drawn in,
//! 64 down from the window's top (under the status lines) and 8 in from its
//! left (inside the safe area, as every document placed by its edges is),
//! above the chat panel.
//! `entries.rs` fills its canvas, `bars.rs` keeps the bars full.

use bevy::prelude::*;

use crate::dom::{Template, document, top_strip};
use crate::html;
use crate::widgets::UiId;

/// The form the list's ids are in.
const FORM: &str = "group_members";

/// The list: only the entries themselves are in front of the map (the form
/// has no height, and the list is in its flow, as the effect bar's row, so
/// the pointer finds it).
pub(super) static MEMBERS: Template = html!(
    "group_members",
    r#"
<form id="group_members" align="left">
  <div id="list" margin-top="64" margin-left="8">
    <canvas id="entries"/>
  </div>
</form>
"#
);

/// On the canvas the entries are drawn in.
#[derive(Component)]
pub(super) struct MembersCanvas;

pub(super) fn spawn_members(mut commands: Commands) {
    // Over the maps, as the minimap and the tracked quest are.
    let over = (document(&MEMBERS), GlobalZIndex(10));
    commands.spawn(over).insert(top_strip());
}

/// Marks the canvas once it is built.
pub(super) fn bind_members(mut commands: Commands, new: Query<(Entity, &UiId), Added<UiId>>) {
    for (entity, id) in &new {
        if id.parts() == (FORM, "entries") {
            commands.entity(entity).insert(MembersCanvas);
        }
    }
}
