//! A warm light over every town on the world map, its glow reaching further
//! the larger the town, so towns glow at night and are easy to find. It is on
//! all the time: the sun drowns it out by day. `glow` also sizes the World
//! Gates' white light (`gate_view`).

use bevy::prelude::*;
use shared::poi::PoiKind;

use super::poi_model::BASE_RADIUS;

/// How high a town's light hangs above its token's centre, as a share of how
/// far its glow reaches: higher for a wider glow, so its middle isn't much
/// brighter than its edge.
const HEIGHT_SHARE: f32 = 0.75;

/// The lowest a town's light hangs, in grid points: well above the houses,
/// so they don't glare white by day.
const LOWEST: f32 = 8.0;

/// How brightly a glow lights the ground at its edge, in lumens a square grid
/// point (before the range's fading). Tuned at night against the ambient fill.
const EDGE_LUMENS: f32 = 300_000.0;

/// Lamplight: a warm orange-yellow.
const COLOUR: Color = Color::srgb(1.0, 0.72, 0.38);

/// How far a town's glow reaches on the ground, in base radii (owner,
/// 2026-12-09: every town's glow at least as wide as its base, a city's about
/// three times a town's).
pub(super) fn reach_by_base(kind: PoiKind) -> Option<f32> {
    match kind {
        PoiKind::Hamlet => Some(1.25),
        PoiKind::Village => Some(1.5),
        PoiKind::Town => Some(1.75),
        PoiKind::City => Some(5.25),
        _ => None,
    }
}

/// A point light `height` above the ground whose glow is as bright at `reach`
/// along the ground as every other's: its brightness and range. The range is
/// twice the way to that edge, so Bevy's fading towards the range dims the
/// edge only a little (and the same for every light).
pub(super) fn glow(reach: f32, height: f32) -> (f32, f32) {
    let to_edge = reach.hypot(height);
    (EDGE_LUMENS * to_edge * to_edge, 2.0 * to_edge)
}

/// How far over the ground a town's light is besides its height, in 3D units.
const RAISED: f32 = 1.2;

/// Puts a town's light on its token's view, on the ground; nothing for any other kind of poi. Hidden with
/// the view, so only towns in the window light anything, which keeps the
/// lights few enough for WebGL 2.
pub(super) fn attach(commands: &mut Commands, view: Entity, kind: PoiKind) {
    let Some(share) = reach_by_base(kind) else {
        return;
    };
    let reach = BASE_RADIUS * share;
    let height = (reach * HEIGHT_SHARE).max(LOWEST);
    let (intensity, range) = glow(reach, height);
    let light = commands
        .spawn((
            PointLight {
                color: COLOUR,
                intensity,
                range,
                radius: 0.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, height + RAISED, 0.0),
        ))
        .id();
    commands.entity(view).add_child(light);
}

#[cfg(test)]
mod tests;
