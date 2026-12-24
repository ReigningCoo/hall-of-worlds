//! Turning creatures' models towards the way their owners face
//! (`common::Facing`), smoothly, or at once with Reduce Motion. A model
//! whose owner faces no way turns to the camera, as the icons do. One lying
//! down (`common::Lying`, a body) is laid on its side along its heading,
//! tipping over as it collapses; one vanishing (`common::Vanishing`) shrinks
//! into the ground, unless it fades (`fade`).

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use super::{ModelAnchor, TokenAssets, TokenView};
use crate::common::{Facing, Lying, Preferences, Vanishing};
use crate::view3d::ViewCamera;
use crate::view3d::place::ViewRoll;

/// How fast a model turns towards its heading, at most: radians a second
/// (about two turns a second, so a quick turn still reads as a turn). The
/// player waits this long to turn before travelling on the world map.
pub const TURN_SPEED: f32 = 4.0 * PI;

/// The models' anchors' rotation about the vertical: towards their owner's
/// heading, from where it was shown last frame.
pub fn turn_models(
    time: Res<Time>,
    preferences: Res<Preferences>,
    camera: Single<&Transform, (With<ViewCamera>, Without<ModelAnchor>)>,
    roll: Res<ViewRoll>,
    views: Query<&TokenView>,
    facings: Query<(&Facing, Option<&Lying>, Option<&Vanishing>)>,
    mut anchors: Query<(&mut ModelAnchor, &ChildOf, &mut Transform)>,
) {
    let snap = preferences.graphics.reduce_motion;
    let now = time.elapsed_secs();
    let most = TURN_SPEED * time.delta_secs();
    // Anchors stand in the view's roll (the Hall's twist at the player).
    let to_camera = TokenAssets::icon_rotation(roll.0.inverse() * camera.rotation);
    for (mut anchor, child_of, mut transform) in &mut anchors {
        let facing = views
            .get(child_of.parent())
            .ok()
            .and_then(|view| facings.get(view.owner).ok());
        let Some((facing, lying, vanishing)) = facing else {
            anchor.angle = None;
            transform.rotation = to_camera;
            continue;
        };
        // The model's front (+z) along the heading: east is +x, south +z.
        let wanted = FRAC_PI_2 - facing.0.radians();
        let shown = match anchor.angle {
            Some(was) if !snap => was + shortest(wanted - was).clamp(-most, most),
            _ => wanted,
        };
        anchor.angle = Some(shown.rem_euclid(TAU));
        transform.rotation = Quat::from_rotation_y(shown);
        if let Some(lying) = lying {
            lay_down(&mut transform, lying, lying.fallen(now));
        }
        let shrinking = vanishing.filter(|vanishing| !vanishing.fades);
        if let Some(left) = shrinking.and_then(|vanishing| vanishing.left(now)) {
            transform.scale *= left;
        }
    }
}

/// Lays a model on its right side (its up turned to its right), raised and
/// moved so it lies on the ground over its place: `fallen` of the way there
/// from standing (0) to lying (1), the knees buckling first
/// (`animation`) and the trunk tipping over after, faster as it goes. Its
/// translation was set this frame (`place_camera_and_tokens`), so this adds
/// to it once.
fn lay_down(transform: &mut Transform, lying: &Lying, fallen: f32) {
    if lying.flat {
        return;
    }
    let along = transform.rotation;
    let tip = tipped(fallen);
    let flat = Vec3::new(lying.shift, lying.lift, 0.0);
    let offset = flat * tip * super::MODEL_SCALE;
    transform.translation += along * offset;
    transform.rotation = along * Quat::from_rotation_z(FRAC_PI_2 * tip);
}

/// How far over a collapsing body has tipped, 0 to 1, by how far through
/// its collapse it is: nothing while the knees buckle (the first quarter),
/// then falling as under its weight.
fn tipped(fallen: f32) -> f32 {
    let over = ((fallen - 0.25) / 0.75).clamp(0.0, 1.0);
    over * over
}

/// An angle brought into -π to π: the short way round.
fn shortest(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}
