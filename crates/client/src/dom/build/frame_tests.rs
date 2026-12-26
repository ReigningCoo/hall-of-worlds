//! Building with Bevy's own interface systems running, so that what they are
//! ordered against is really there: a circle in the order stops the app.

use bevy::camera::visibility::VisibilityPlugin;
use bevy::prelude::*;
use bevy::ui::ComputedStackIndex;

use super::tests::{app, find};
use crate::dom::{Dom, Template, document};
use crate::html;

static LIST: Template = html!(
    "list",
    r#"<form id="l">
        <template id="row"><p id="words">A row</p></template>
        <div id="rows"/>
    </form>"#
);

/// Asked for in `Update`, as panels do: the rows built again.
fn build_again(mut dom: Dom) {
    dom.empty("l/rows");
    dom.copy_template("l/row", "l/rows", 0);
}

#[test]
fn rows_built_again_are_shown_and_in_front_the_same_frame() {
    let mut app = app();
    app.add_plugins((
        bevy::transform::TransformPlugin,
        bevy::input::InputPlugin,
        bevy::input_focus::InputFocusPlugin,
        bevy::clipboard::ClipboardPlugin,
        bevy::picking::DefaultPickingPlugins,
        bevy::window::WindowPlugin::default(),
        bevy::text::TextPlugin,
        VisibilityPlugin,
        bevy::ui::UiPlugin,
    ))
    .init_asset::<TextureAtlasLayout>()
    .init_asset::<Mesh>()
    .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
    .add_systems(Update, build_again);
    app.world_mut().spawn(document(&LIST));
    // More than one, as the first makes everything at once.
    for frame in 0..5 {
        app.update();
        let (rows, row) = (find(&mut app, "l/rows"), find(&mut app, "l/words.0"));
        let shown = app.world().get::<InheritedVisibility>(row).unwrap().get();
        assert!(shown, "not shown in frame {frame}");
        let depth = |of| app.world().get::<ComputedStackIndex>(of).unwrap().0;
        let (behind, front) = (depth(rows), depth(row));
        assert!(front > behind, "{front} over {behind} in frame {frame}");
    }
}
