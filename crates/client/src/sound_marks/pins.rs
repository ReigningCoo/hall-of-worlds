//! A marker whose sound was made off the screen is pinned at the screen's
//! edge, in its direction, as a small round mark fading with it.

use bevy::prelude::*;

use super::look::left;
use super::spawn::Mark;
use crate::view3d::ViewCamera;

/// The pin's width, in interface pixels.
const PIN: f32 = 20.0;
/// How far in from the screen's edge a pin sits, in interface pixels.
const MARGIN: f32 = 6.0;

/// Where a point projected to `at` (logical pixels) is pinned on a screen
/// `size` across, or none while it is on the screen.
pub(super) fn pinned_at(at: Vec2, size: Vec2, inset: f32) -> Option<Vec2> {
    let inside = at.x >= 0.0 && at.y >= 0.0 && at.x <= size.x && at.y <= size.y;
    if inside {
        return None;
    }
    let middle = size / 2.0;
    let way = at - middle;
    let room = (middle - Vec2::splat(inset)).max(Vec2::splat(1.0));
    // How far along `way` the edge is met first.
    let scale = (room.x / way.x.abs().max(1e-3)).min(room.y / way.y.abs().max(1e-3));
    Some(middle + way * scale.min(1.0))
}

/// Each marker off the screen gets its pin placed and faded; one on the
/// screen has none.
pub(super) fn show_pins(
    (time, ui_scale): (Res<Time>, Res<UiScale>),
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    mut marks: Query<(&mut Mark, &GlobalTransform)>,
    mut pins: Query<(&mut Node, &mut BackgroundColor, &mut BorderColor)>,
    mut commands: Commands,
) {
    let (camera, eye) = *camera;
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    let scale = ui_scale.0.max(0.01);
    let now = time.elapsed_secs();
    for (mut mark, place) in &mut marks {
        let projected = camera.world_to_viewport(eye, place.translation());
        let edge = match projected {
            Ok(at) => pinned_at(at, size, (MARGIN + PIN / 2.0) * scale),
            // Behind the camera: straight down the screen's middle.
            Err(_) => Some(Vec2::new(
                size.x / 2.0,
                size.y - (MARGIN + PIN / 2.0) * scale,
            )),
        };
        let Some(edge) = edge else {
            if let Some(pin) = mark.pin.take() {
                commands.entity(pin).despawn();
            }
            continue;
        };
        let alpha = mark.strength * left(now - mark.born);
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(edge.x / scale - PIN / 2.0),
            top: px(edge.y / scale - PIN / 2.0),
            width: px(PIN),
            height: px(PIN),
            border: UiRect::all(px(2.0)),
            border_radius: BorderRadius::all(percent(50.0)),
            ..default()
        };
        let fill = Color::srgba(1.0, 1.0, 1.0, alpha * 0.5);
        let rim = BorderColor::all(Color::srgba(1.0, 1.0, 1.0, alpha));
        match mark.pin.and_then(|pin| pins.get_mut(pin).ok()) {
            Some((mut shown, mut background, mut border)) => {
                *shown = node;
                background.0 = fill;
                *border = rim;
            }
            None => {
                let pin = commands.spawn((node, BackgroundColor(fill), rim, Pickable::IGNORE));
                mark.pin = Some(pin.id());
            }
        }
    }
}
