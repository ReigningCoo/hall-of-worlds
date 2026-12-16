//! Drawing the open menu over the view: a layer across the window taking the
//! pointer (`dom::OwnPointer`, so nothing behind it is pointed at or named),
//! holding the buttons, the centre label, the tooltip and, when pushed in
//! from an edge, a line back to the point. Grows in quickly from its centre,
//! or not at all with Reduce Motion.

mod opens;
mod parts;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::geometry::{clamp_centre, extent};
use super::layout::has_groups;
use super::shown::{Shown, shown};
use super::state::Using;
use crate::common::{FabMenu, Preferences};
use crate::dom::{OwnPointer, Pictures};
use crate::widgets::layer_z;

pub use parts::Hub;

/// How long growing in takes, in seconds.
const GROW: f32 = 0.12;
/// How small it starts.
const START_SCALE: f32 = 0.7;

/// The layer, while the menu is open.
#[derive(Component)]
pub struct MenuLayer;

/// Keeps the layer to the menu: spawned on opening, drawn again when what it
/// shows changes, gone on closing.
#[allow(clippy::too_many_arguments)]
pub fn draw_menu(
    mut commands: Commands,
    menu: Res<FabMenu>,
    mut using: ResMut<Using>,
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    preferences: Res<Preferences>,
    (assets, pictures): (Res<AssetServer>, Res<Pictures>),
    layer: Query<Entity, With<MenuLayer>>,
    mut hubs: Query<&mut UiTransform, With<Hub>>,
    mut last: Local<Option<Shown>>,
) {
    let Some(target) = menu.target().filter(|_| !menu.items.is_empty()) else {
        for entity in &layer {
            commands.entity(entity).despawn();
        }
        *last = None;
        return;
    };
    let room = Vec2::new(window.width(), window.height()) / scale.0;
    let centre = clamp_centre(using.point, room, extent(has_groups(&menu.items)));
    if using.centre != centre {
        using.centre = centre;
    }
    let grown = match preferences.graphics.reduce_motion {
        true => 1.0,
        false => (using.open_for / GROW).min(1.0),
    };
    let size = Vec2::splat(START_SCALE + (1.0 - START_SCALE) * grown);
    for mut turn in &mut hubs {
        if turn.scale != size {
            turn.scale = size;
        }
    }
    let now = shown(&using, &menu.items, &target.name);
    if last.as_ref() == Some(&now) && !layer.is_empty() {
        return;
    }
    let draw =
        |layer: &mut ChildSpawnerCommands| parts::spawn(layer, &now, size, &assets, &pictures);
    match layer.iter().next() {
        Some(entity) => {
            commands.entity(entity).despawn_related::<Children>();
            commands.entity(entity).with_children(draw);
        }
        None => {
            let z = GlobalZIndex(layer_z(0) - 1);
            commands
                .spawn((across_window(), MenuLayer, OwnPointer, z))
                .with_children(draw);
        }
    }
    *last = Some(now);
}

/// The layer across the window.
fn across_window() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    }
}
