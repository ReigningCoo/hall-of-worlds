//! Birds', fish's and reptiles' cuts: a breast, a leg or thigh, a wing, the
//! plucked bird or its frame, a fish fillet and a tail in its skin. A bird's
//! plucked skin is drawn cream, whatever its feathers were.

use bevy::prelude::*;

use super::super::herb::kit::Kit;
use super::joints::bone;
use super::{Cut, Paints};

/// Draws one of these cuts; false for any other.
pub(super) fn draw(kit: &mut Kit, paints: &Paints, cut: Cut) -> bool {
    match cut {
        Cut::Breast => breast(kit, paints),
        Cut::BirdLeg => bird_leg(kit, paints),
        Cut::Wing => wing(kit, paints),
        Cut::Bird => bird(kit, paints),
        Cut::Fillet => fillet(kit, paints),
        Cut::Tail => tail(kit, paints),
        _ => return false,
    }
    true
}

/// A plump breast, its skin over the top and the flesh along one side.
fn breast(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.meat,
        Vec3::new(0.0, 0.0, 0.05),
        Vec3::new(0.9, 0.3, 0.46),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.fat,
        Vec3::new(-0.05, 0.06, -0.05),
        Vec3::new(0.82, 0.28, 0.4),
        (0.0, 0.0),
    );
}

/// A drumstick and thigh: plump at one end, the bone's knob at the other.
fn bird_leg(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.fat,
        Vec3::new(-0.35, 0.0, 0.0),
        Vec3::new(0.6, 0.34, 0.42),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.fat,
        Vec3::new(0.3, 0.0, 0.0),
        Vec3::new(0.45, 0.24, 0.26),
        (0.0, 0.0),
    );
    bone(
        kit,
        paints,
        Vec3::new(0.5, 0.02, 0.0),
        Vec3::new(1.0, 0.02, 0.0),
        0.07,
    );
}

/// A wing in three joints, folded a little.
fn wing(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.fat,
        Vec3::new(-0.55, 0.0, 0.05),
        Vec3::new(0.42, 0.2, 0.22),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.fat,
        Vec3::new(0.05, 0.0, -0.12),
        Vec3::new(0.4, 0.16, 0.18),
        (0.45, 0.0),
    );
    kit.blob(
        &paints.fat,
        Vec3::new(0.6, 0.0, -0.05),
        Vec3::new(0.32, 0.08, 0.14),
        (-0.5, 0.0),
    );
}

/// A plucked bird lying on its back, legs folded at one end.
fn bird(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.fat,
        Vec3::new(-0.15, 0.0, 0.0),
        Vec3::new(0.8, 0.45, 0.58),
        (0.0, 0.0),
    );
    for z in [-0.28, 0.28] {
        let knee = Vec3::new(0.45, 0.25, z);
        kit.blob(&paints.fat, knee, Vec3::new(0.32, 0.18, 0.16), (0.0, 0.0));
        bone(
            kit,
            paints,
            knee,
            knee + Vec3::new(0.45, 0.05, -z * 0.4),
            0.05,
        );
    }
}

/// A fish fillet: long, flat and tapering, its flakes paler.
fn fillet(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.meat,
        Vec3::new(-0.2, 0.0, 0.0),
        Vec3::new(0.85, 0.12, 0.38),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.meat,
        Vec3::new(0.55, 0.0, 0.0),
        Vec3::new(0.5, 0.08, 0.2),
        (0.0, 0.0),
    );
    for n in 0..4 {
        let x = -0.6 + n as f32 * 0.35;
        let flake = Cuboid::new(0.03, 0.02, 0.5 - n as f32 * 0.07)
            .mesh()
            .build();
        let at = Transform::from_xyz(x, 0.11, 0.0).with_rotation(Quat::from_rotation_y(0.3));
        kit.mesh(flake, &paints.fat, at);
    }
}

/// A tail in its skin, tapering and flattened, a ridge along its top and
/// the meat showing at its cut end.
fn tail(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.meat,
        Vec3::new(-0.88, 0.0, 0.0),
        Vec3::new(0.06, 0.2, 0.26),
        (0.0, 0.0),
    );
    for n in 0..6 {
        let t = n as f32 / 5.0;
        let x = -0.75 + t * 1.6;
        let girth = 0.3 * (1.0 - t * 0.75);
        let scale = Vec3::new(0.24, girth * 0.7, girth);
        kit.blob(&paints.skin, Vec3::new(x, 0.0, 0.0), scale, (0.0, 0.0));
        let ridge = Vec3::new(x, girth * 0.68, 0.0);
        kit.blob(&paints.hoof, ridge, Vec3::new(0.08, 0.06, 0.05), (0.0, 0.0));
    }
}
