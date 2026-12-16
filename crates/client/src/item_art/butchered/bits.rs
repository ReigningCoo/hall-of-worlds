//! Hard bits taken with the organs: stones (an ox bezoar, a bezoar) as small
//! lumps, marrow in its cut bone, the os cordis, a wishbone, a shoulder
//! blade, and antler velvet in the animal's coat.

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

use super::super::herb::kit::{Kit, wobble};
use super::shapes::{curve, lump, paint};
use super::{Organ, Paints};

/// Draws one of these bits; false for any other.
pub(super) fn draw(kit: &mut Kit, paints: &Paints, organ: Organ) -> bool {
    match organ {
        Organ::Gallstone => stones(kit, (196, 146, 62)),
        Organ::Bezoar => stones(kit, (82, 72, 52)),
        Organ::Marrow => marrow(kit, paints),
        Organ::OsCordis => os_cordis(kit, paints),
        Organ::Wishbone => wishbone(kit, paints),
        Organ::ShoulderBlade => shoulder_blade(kit, paints),
        Organ::AntlerVelvet => velvet(kit, paints),
        _ => return false,
    }
    true
}

/// A smooth stone with two smaller beside it, polished.
fn stones(kit: &mut Kit, colour: (u8, u8, u8)) {
    let p = paint(kit, colour, true);
    lump(kit, &p, [-0.25, 0.0, 0.0], [0.6, 0.4, 0.45], 0.4);
    for n in 0..2 {
        let x = 0.5 + n as f32 * 0.32;
        let z = wobble(n, 7, 1) * 0.25;
        lump(kit, &p, [x, -0.05, z], [0.2, 0.15, 0.17], 0.0);
    }
}

/// A length of cut bone, the marrow showing at both ends.
fn marrow(kit: &mut Kit, paints: &Paints) {
    let marrow = paint(kit, (232, 192, 140), true);
    kit.rod(
        &paints.bone,
        Vec3::new(-0.85, 0.0, 0.0),
        Vec3::new(0.85, 0.0, 0.0),
        0.36,
    );
    kit.rod(
        &marrow,
        Vec3::new(-0.88, 0.0, 0.0),
        Vec3::new(0.88, 0.0, 0.0),
        0.22,
    );
}

/// The little cross-shaped bone from a heart.
fn os_cordis(kit: &mut Kit, paints: &Paints) {
    kit.rod(
        &paints.bone,
        Vec3::new(-0.9, 0.0, 0.1),
        Vec3::new(0.9, 0.0, -0.1),
        0.16,
    );
    kit.rod(
        &paints.bone,
        Vec3::new(-0.2, 0.0, -0.45),
        Vec3::new(0.1, 0.0, 0.45),
        0.13,
    );
}

/// A wishbone: a V of thin bone joined by a knob at its point.
fn wishbone(kit: &mut Kit, paints: &Paints) {
    let tip = Vec3::new(0.8, 0.0, 0.0);
    for z in [-0.42, 0.42] {
        let points = [
            Vec3::new(-0.9, 0.0, z),
            Vec3::new(-0.2, 0.0, z * 0.85),
            Vec3::new(0.4, 0.0, z * 0.45),
            tip,
        ];
        curve(kit, &paints.bone, &points, 0.06, 0.08);
        lump(kit, &paints.bone, [-0.9, 0.0, z], [0.09, 0.07, 0.09], 0.0);
    }
    lump(kit, &paints.bone, [0.85, 0.0, 0.0], [0.14, 0.1, 0.12], 0.0);
}

/// A shoulder blade: a flat triangle of bone with its ridge and socket.
fn shoulder_blade(kit: &mut Kit, paints: &Paints) {
    let blade = Triangle2d::new(
        Vec2::new(-0.95, -0.45),
        Vec2::new(-0.95, 0.45),
        Vec2::new(0.75, 0.0),
    );
    let mesh = Mesh::from(Extrusion::new(blade, 0.06));
    let flat = Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2));
    kit.mesh(mesh, &paints.bone, flat);
    kit.rod(
        &paints.bone,
        Vec3::new(-0.9, 0.05, 0.1),
        Vec3::new(0.65, 0.05, 0.0),
        0.06,
    );
    lump(kit, &paints.bone, [0.85, 0.0, 0.0], [0.17, 0.12, 0.2], 0.0);
}

/// A growing antler's fork, furred in velvet of the animal's coat.
fn velvet(kit: &mut Kit, paints: &Paints) {
    let beam = [
        Vec3::new(-0.95, 0.0, 0.2),
        Vec3::new(-0.3, 0.0, 0.1),
        Vec3::new(0.3, 0.0, -0.05),
        Vec3::new(0.9, 0.0, -0.3),
    ];
    curve(kit, &paints.skin, &beam, 0.17, 0.12);
    for (from, to) in [((-0.3, 0.1), (0.1, 0.42)), ((0.3, -0.05), (0.75, 0.3))] {
        let from = Vec3::new(from.0, 0.0, from.1);
        let to = Vec3::new(to.0, 0.0, to.1);
        kit.rod(&paints.skin, from, to, 0.11);
        kit.blob(&paints.skin, to, Vec3::splat(0.13), (0.0, 0.0));
    }
    lump(kit, &paints.skin, [0.9, 0.0, -0.3], [0.14, 0.13, 0.14], 0.0);
}
