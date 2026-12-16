//! Big cuts on or off the bone: a leg, a rack of ribs, a shoulder, rounds of
//! neck, a shank, a tied joint, and the plain slab for anything else. Each
//! lies along x, about 2 long and 1 across.

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

use super::super::herb::kit::Kit;
use super::{Cut, Paints};

/// Draws one of these cuts; anything else is drawn as the slab.
pub(super) fn draw(kit: &mut Kit, paints: &Paints, cut: Cut) {
    match cut {
        Cut::Leg => leg(kit, paints),
        Cut::Rack => rack(kit, paints),
        Cut::Shoulder => shoulder(kit, paints),
        Cut::Neck => neck(kit, paints),
        Cut::Shank => shank(kit, paints),
        Cut::Joint => joint(kit, paints),
        _ => slab(kit, paints),
    }
}

/// A bone from `from` to `to` with a knob at the far end.
pub(super) fn bone(kit: &mut Kit, paints: &Paints, from: Vec3, to: Vec3, radius: f32) {
    kit.rod(&paints.bone, from, to, radius);
    kit.blob(&paints.bone, to, Vec3::splat(radius * 1.8), (0.0, 0.0));
}

/// A leg on the bone: thick at the hip, a fat cap over the top, tapering to
/// the bone's end.
fn leg(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.fat,
        Vec3::new(-0.42, -0.02, -0.12),
        Vec3::new(0.6, 0.36, 0.4),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.meat,
        Vec3::new(-0.25, 0.0, 0.04),
        Vec3::new(0.72, 0.42, 0.46),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.meat,
        Vec3::new(0.4, 0.0, 0.0),
        Vec3::new(0.48, 0.28, 0.3),
        (0.0, 0.0),
    );
    bone(
        kit,
        paints,
        Vec3::new(0.6, 0.05, 0.0),
        Vec3::new(1.15, 0.05, 0.0),
        0.08,
    );
}

/// A rack: the eye of meat along the bottom, the ribs running up the picture.
fn rack(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.fat,
        Vec3::new(0.0, 0.08, 0.05),
        Vec3::new(0.98, 0.2, 0.22),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.meat,
        Vec3::new(0.0, 0.0, 0.25),
        Vec3::new(1.0, 0.24, 0.28),
        (0.0, 0.0),
    );
    for n in 0..6 {
        let x = -0.75 + n as f32 * 0.3;
        kit.rod(
            &paints.bone,
            Vec3::new(x, 0.1, 0.1),
            Vec3::new(x, 0.1, -0.55),
            0.05,
        );
    }
}

/// A shoulder: broad, its flat blade bone showing on top, a rim of fat.
fn shoulder(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.fat,
        Vec3::new(-0.05, -0.03, 0.0),
        Vec3::new(0.92, 0.26, 0.56),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.meat,
        Vec3::new(-0.1, 0.0, 0.0),
        Vec3::new(0.82, 0.3, 0.5),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.meat,
        Vec3::new(0.45, 0.0, 0.12),
        Vec3::new(0.5, 0.26, 0.38),
        (0.3, 0.0),
    );
    kit.blob(
        &paints.bone,
        Vec3::new(-0.2, 0.26, -0.08),
        Vec3::new(0.4, 0.04, 0.22),
        (0.2, 0.0),
    );
}

/// Two rounds of neck lying flat, each with its bone in the middle.
fn neck(kit: &mut Kit, paints: &Paints) {
    for x in [-0.5, 0.5] {
        let base = Vec3::new(x, 0.0, 0.0);
        kit.rod(&paints.fat, base, base + Vec3::Y * 0.26, 0.48);
        kit.rod(&paints.meat, base, base + Vec3::Y * 0.3, 0.44);
        kit.rod(
            &paints.bone,
            base + Vec3::Y * 0.28,
            base + Vec3::Y * 0.32,
            0.12,
        );
    }
}

/// A shank: meat round a long bone showing at both ends.
fn shank(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.meat,
        Vec3::new(-0.1, 0.0, 0.0),
        Vec3::new(0.62, 0.34, 0.36),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.fat,
        Vec3::new(-0.15, 0.12, -0.05),
        Vec3::new(0.4, 0.22, 0.26),
        (0.0, 0.0),
    );
    bone(
        kit,
        paints,
        Vec3::new(-0.2, 0.05, 0.0),
        Vec3::new(0.95, 0.05, 0.0),
        0.08,
    );
    bone(
        kit,
        paints,
        Vec3::new(0.0, 0.05, 0.0),
        Vec3::new(-0.9, 0.05, 0.0),
        0.08,
    );
}

/// A boneless joint rolled and tied with string, a cap of fat along it.
fn joint(kit: &mut Kit, paints: &Paints) {
    let (from, to) = (Vec3::new(-0.8, 0.35, 0.0), Vec3::new(0.8, 0.35, 0.0));
    kit.rod(&paints.meat, from, to, 0.35);
    kit.blob(
        &paints.fat,
        Vec3::new(0.0, 0.45, -0.05),
        Vec3::new(0.78, 0.26, 0.3),
        (0.0, 0.0),
    );
    for x in [-0.5, 0.0, 0.5] {
        let tie = Torus::new(0.35, 0.39).mesh().build();
        let at = Transform::from_xyz(x, 0.35, 0.0).with_rotation(Quat::from_rotation_z(FRAC_PI_2));
        kit.mesh(tie, &paints.string, at);
    }
}

/// A plain slab with its fat and a bone at one end.
fn slab(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.fat,
        Vec3::new(-0.1, -0.03, 0.0),
        Vec3::new(0.95, 0.24, 0.5),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.meat,
        Vec3::new(-0.15, 0.0, 0.0),
        Vec3::new(0.85, 0.27, 0.44),
        (0.0, 0.0),
    );
    bone(
        kit,
        paints,
        Vec3::new(0.45, 0.05, 0.0),
        Vec3::new(1.1, 0.05, 0.0),
        0.09,
    );
}
