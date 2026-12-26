//! The loading screen as markup, and filling its places once it is built.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::front::AtFront;
use super::name::{NamePicture, name};
use super::{BACKGROUND, BarText, LoadingScreen};
use crate::common::interface_area;
use crate::dom::{BuildAtOnce, Template, document};
use crate::html;
use crate::widgets::{MENU_DEPTH, UiId, layer_z};

/// The screen: the name, a picture put in by code, and the bar at the bottom. The dark behind them, and its place over everything, are the
/// document's own node (`spawn_screen`).
pub(super) static LOADING: Template = html!(
    "loading",
    r#"
<form id="loading" fills>
  <div id="screen" fills align="center" valign="middle">
    <canvas id="name"/>
    <progress id="bar" class="loading" value="0" max="1"
              left="32" right="32" bottom="32" height="32"/>
  </div>
</form>
"#
);

pub(super) fn spawn_screen(mut commands: Commands) {
    let fills = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    // Above everything in play, dialogs and all, but not the menus' layers, so
    // the system menu can be the startup menu over it.
    let over = GlobalZIndex(layer_z(MENU_DEPTH) - 1);
    // The one document the first frame shows: the others wait (`dom`).
    let screen = (
        LoadingScreen,
        BuildAtOnce,
        BackgroundColor(BACKGROUND),
        over,
    );
    commands.spawn((screen, document(&LOADING))).insert(fills);
}

/// Fills the screen's places as soon as it is built, in the same frame: the
/// name, already the size it should be, and the bar's words marked for their
/// colour.
#[allow(clippy::too_many_arguments)]
pub(super) fn bind_screen(
    new: Query<(Entity, &UiId), Added<UiId>>,
    children: Query<&Children>,
    texts: Query<(), With<Text>>,
    window: Single<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    front: Res<AtFront>,
    picture: Res<NamePicture>,
    mut commands: Commands,
) {
    for (entity, id) in &new {
        match id.parts() {
            ("loading", "name") => {
                let window = interface_area(&window, &ui_scale);
                let name = name(&picture, window, front.0);
                commands.entity(entity).with_child(name);
            }
            ("loading", "bar") => {
                let words = children.iter_descendants(entity);
                if let Some(words) = words.into_iter().find(|child| texts.contains(*child)) {
                    commands.entity(words).insert(BarText);
                }
            }
            _ => {}
        }
    }
}
