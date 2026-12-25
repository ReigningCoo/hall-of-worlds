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

/// The list: only the entries themselves are in front of the map. A `<form>`
/// round them would be too, as wide as the window, so there is none, as in
/// the effect bar.
pub(super) static MEMBERS: Template = html!(
    "group_members",
    r#"
<div id="list" form="group_members" margin-top="64" margin-left="8">
  <canvas id="entries" form="group_members"/>
</div>
"#
);

/// On the canvas the entries are drawn in.
#[derive(Component)]
pub(super) struct MembersCanvas;

pub(super) fn spawn_members(mut commands: Commands) {
    // Over the maps, as the minimap and the tracked quest are.
    let over = (document(&MEMBERS), GlobalZIndex(10));
    let left = Node {
        align_items: AlignItems::FlexStart,
        ..top_strip()
    };
    commands.spawn(over).insert(left);
}

/// Marks the canvas once it is built.
pub(super) fn bind_members(mut commands: Commands, new: Query<(Entity, &UiId), Added<UiId>>) {
    for (entity, id) in &new {
        if id.parts() == (FORM, "entries") {
            commands.entity(entity).insert(MembersCanvas);
        }
    }
}
