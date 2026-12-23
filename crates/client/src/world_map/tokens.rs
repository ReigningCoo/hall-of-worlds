//! Resting tokens on the terrain, and hiding those outside the window.

use bevy::prelude::*;

use super::rivers::KnownRivers;
use super::terrain::{HeightCache, ViewSquare};
use super::view_square;
use crate::common::{
    CurrentWorld, GameClock, MapPosition, Other, Preferences, SmoothPosition, Target,
};
use crate::player::Player;
use crate::surface_style::SurfaceStyle;
use crate::view3d::{OrbitCamera, RingCorner, RingGround, TOKEN_DIAMETER, TokenView, ViewCamera};

/// Every frame, after `view3d` has placed the tokens: rests each one
/// on the drawn ground at its own point (owner), so a poi's flat base
/// meets the ground at the poi. On a slope the uphill edge dips into it. Also
/// finds the ground the target's ring is drawn on.
#[allow(clippy::too_many_arguments)]
pub(super) fn rest_tokens_on_terrain(
    world: Res<CurrentWorld>,
    clock: Res<GameClock>,
    style: Res<SurfaceStyle>,
    known_rivers: Res<KnownRivers>,
    cache: Option<ResMut<HeightCache>>,
    target: Res<Target>,
    others: Query<&Other>,
    mut views: Query<(Entity, &TokenView, &mut Transform)>,
    mut ring: ResMut<RingGround>,
) {
    ring.view = None;
    ring.corners.clear();
    let Some(mut cache) = cache else {
        return;
    };
    let water_level = world.water_level(&clock);
    for (entity, view, mut transform) in &mut views {
        // Where `view3d` put it (one unit a grid point here), gliding or not.
        let (x, z) = (transform.translation.x, transform.translation.z);
        let mut height_at = |x: f32, z: f32| {
            super::terrain::shown_height_at(
                &mut cache,
                &world.surface,
                &world.climate,
                &world.vegetation,
                &known_rivers,
                &style,
                water_level,
                (f64::from(x), f64::from(z)),
            )
        };
        let ground = height_at(x, z);
        transform.translation.y = ground;
        if (others.get(view.owner)).is_ok_and(|other| target.0 == Some(other.id)) {
            ring.view = Some(entity);
            ring.feet = transform.translation;
            let feet = Vec2::new(x, z);
            ring.corners = squares_corners(feet, view.ring_radius())
                .map(|at| RingCorner {
                    at: Vec3::new(at.x, height_at(at.x, at.y), at.y),
                    from: at - feet,
                })
                .collect();
        }
    }
}

/// The corners of the terrain's triangles within `reach` of `middle`, facing
/// up: two a grid square, split from its north-east to its south-west corner
/// as the terrain is (`terrain::TerrainGrid::height_at`).
fn squares_corners(middle: Vec2, reach: f32) -> impl Iterator<Item = Vec2> {
    let first = (middle - reach).floor().as_ivec2();
    let last = (middle + reach).floor().as_ivec2();
    (first.y..=last.y).flat_map(move |y| {
        (first.x..=last.x).flat_map(move |x| {
            [(0, 0), (0, 1), (1, 0), (1, 0), (0, 1), (1, 1)]
                .map(|(dx, dy)| Vec2::new((x + dx) as f32, (y + dy) as f32))
        })
    })
}

/// Every frame: hides tokens that aren't wholly inside the terrain window,
/// so none hang over its edges or float beyond them.
pub(super) fn hide_tokens_outside_window(
    player: Single<&MapPosition, With<Player>>,
    orbit: Single<&OrbitCamera, With<ViewCamera>>,
    positions: Query<&SmoothPosition>,
    mut views: Query<(&TokenView, &mut Visibility)>,
    preferences: Res<Preferences>,
) {
    let square = view_square(&orbit, preferences.graphics.view_distance);
    let inner = ViewSquare {
        half: square.half - TOKEN_DIAMETER / 2.0,
        ..square
    };
    for (view, mut visibility) in &mut views {
        let Ok(position) = positions.get(view.owner) else {
            continue;
        };
        // Relative to the window's centre, the player's grid point.
        let offset = Vec2::new(
            (position.x - player.x as f64) as f32,
            (position.y - player.y as f64) as f32,
        );
        visibility.set_if_neq(if inner.contains(offset) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests;
