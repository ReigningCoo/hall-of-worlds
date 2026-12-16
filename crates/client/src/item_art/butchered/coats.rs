//! What grows on the animal, in its own coat colour (owner, 2026-12-15): a fan
//! of feathers, a heap of down, a hank of hair tied at one end and a shaggy
//! roll of fleece.

use bevy::prelude::*;

use super::super::herb::kit::{Kit, wobble};
use super::Paints;
use super::shapes::lump;

/// Feathers fanned out a little from their quills, each vane in the coat
/// with a lighter or darker tip.
pub(super) fn feathers(kit: &mut Kit, paints: &Paints) {
    let root = Vec3::new(-0.95, 0.0, 0.0);
    for n in 0..5 {
        let a = -0.36 + n as f32 * 0.18;
        let way = Vec3::new(a.cos(), 0.0, a.sin());
        let yaw = -a;
        kit.rod(&paints.bone, root, root + way * 1.9, 0.02);
        let y = Vec3::Y * 0.03 * n as f32;
        kit.blob(
            &paints.skin,
            root + way * 1.05 + y,
            Vec3::new(0.8, 0.03, 0.15),
            (yaw, 0.0),
        );
        let tip = root + way * 1.6 + y + Vec3::Y * 0.01;
        kit.blob(&paints.shade, tip, Vec3::new(0.25, 0.03, 0.12), (yaw, 0.0));
    }
}

/// A heap of soft down, puffs over puffs.
pub(super) fn down(kit: &mut Kit, paints: &Paints) {
    for n in 0..14 {
        let x = wobble(n, 17, 1) * 0.7;
        let z = wobble(n, 17, 2) * 0.3;
        let size = 0.18 + wobble(n, 17, 3).abs() * 0.1;
        let y = 0.1 + (0.7 - x.abs()) * 0.2;
        let paint = if n % 3 == 0 {
            &paints.shade
        } else {
            &paints.skin
        };
        lump(kit, paint, [x, y, z], [size, size * 0.8, size], 0.0);
    }
}

/// A hank of long hair, gathered and tied at one end, the ends spread.
pub(super) fn hair(kit: &mut Kit, paints: &Paints) {
    for n in 0..12 {
        let z = -0.25 + n as f32 * 0.045;
        let end = Vec3::new(0.95, 0.0, z * 1.6 + wobble(n, 19, 1) * 0.08);
        let start = Vec3::new(-0.75, 0.02, z * 0.4);
        let paint = if n % 3 == 1 {
            &paints.shade
        } else {
            &paints.skin
        };
        kit.rod(paint, start, end, 0.03);
    }
    kit.rod(
        &paints.string,
        Vec3::new(-0.72, 0.02, -0.16),
        Vec3::new(-0.72, 0.02, 0.16),
        0.07,
    );
    lump(
        kit,
        &paints.skin,
        [-0.85, 0.02, 0.0],
        [0.13, 0.08, 0.13],
        0.0,
    );
}

/// A shorn fleece rolled up, its curly locks all over it.
pub(super) fn fleece(kit: &mut Kit, paints: &Paints) {
    let roll = Vec3::new(0.0, 0.1, 0.0);
    kit.rod(
        &paints.skin,
        roll - Vec3::X * 0.75,
        roll + Vec3::X * 0.75,
        0.36,
    );
    for x in [-0.75, 0.75] {
        lump(kit, &paints.skin, [x, 0.1, 0.0], [0.15, 0.36, 0.36], 0.0);
    }
    for n in 0..22 {
        let x = wobble(n, 21, 1) * 0.8;
        let a = wobble(n, 21, 2) * 1.5;
        let at = [x, 0.1 + a.cos() * 0.35, a.sin() * 0.35];
        let paint = if n % 2 == 0 {
            &paints.shade
        } else {
            &paints.skin
        };
        lump(kit, paint, at, [0.11, 0.09, 0.11], wobble(n, 21, 3));
    }
}
