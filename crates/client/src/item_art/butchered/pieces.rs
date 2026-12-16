//! Flatter and smaller cuts: a belly or brisket slab in layers, a steak or
//! chop, a pair of trotters and a heap of scraps.

use bevy::prelude::*;

use super::super::herb::kit::{Kit, wobble};
use super::{Cut, Paints};

/// Draws one of these cuts; false for any other.
pub(super) fn draw(kit: &mut Kit, paints: &Paints, cut: Cut) -> bool {
    match cut {
        Cut::Belly => belly(kit, paints),
        Cut::Steak => steak(kit, paints),
        Cut::Trotters => trotters(kit, paints),
        Cut::Scraps => scraps(kit, paints),
        _ => return false,
    }
    true
}

/// A slab lying on its cut side, its layers of meat and fat running along
/// it, a rind of fat along the top edge.
fn belly(kit: &mut Kit, paints: &Paints) {
    const LAYER: f32 = 0.16;
    for n in 0..6 {
        let paint = if n % 2 == 0 {
            &paints.fat
        } else {
            &paints.meat
        };
        let z = LAYER * (n as f32 - 2.5);
        let layer = Cuboid::new(1.9, 0.25, LAYER).mesh().build();
        kit.mesh(layer, paint, Transform::from_xyz(0.0, 0.125, z));
    }
}

/// A steak or chop: an oval of meat in its rim of fat, its bone across it.
fn steak(kit: &mut Kit, paints: &Paints) {
    kit.blob(
        &paints.fat,
        Vec3::ZERO,
        Vec3::new(0.95, 0.12, 0.62),
        (0.0, 0.0),
    );
    kit.blob(
        &paints.meat,
        Vec3::new(0.06, 0.02, 0.03),
        Vec3::new(0.84, 0.13, 0.54),
        (0.0, 0.0),
    );
    // The bone's T across the top, cut flush with the meat.
    let upright = Cuboid::new(0.08, 0.04, 0.9).mesh().build();
    kit.mesh(upright, &paints.bone, Transform::from_xyz(-0.2, 0.14, 0.0));
    let bar = Cuboid::new(0.5, 0.04, 0.08).mesh().build();
    kit.mesh(bar, &paints.bone, Transform::from_xyz(-0.45, 0.14, -0.1));
}

/// Two feet side by side, their cloven toes at one end.
fn trotters(kit: &mut Kit, paints: &Paints) {
    for z in [-0.26, 0.26] {
        kit.blob(
            &paints.skin,
            Vec3::new(-0.1, 0.0, z),
            Vec3::new(0.75, 0.22, 0.22),
            (0.0, 0.0),
        );
        kit.blob(
            &paints.meat,
            Vec3::new(-0.82, 0.0, z),
            Vec3::new(0.06, 0.18, 0.18),
            (0.0, 0.0),
        );
        for toe in [-0.08, 0.08] {
            let at = Vec3::new(0.72, -0.02, z + toe);
            kit.blob(&paints.hoof, at, Vec3::new(0.16, 0.12, 0.08), (0.0, 0.0));
        }
    }
}

/// A heap of small scraps of meat and fat.
fn scraps(kit: &mut Kit, paints: &Paints) {
    for n in 0..11 {
        let paint = if n % 4 == 3 {
            &paints.fat
        } else {
            &paints.meat
        };
        let x = wobble(n, 0, 1) * 0.55;
        let z = wobble(n, 0, 2) * 0.4;
        let y = 0.12 + (1.0 - x.abs()) * 0.12;
        let size = 0.2 + wobble(n, 0, 3).abs() * 0.1;
        let scale = Vec3::new(size, size * 0.6, size * 0.8);
        kit.blob(
            paint,
            Vec3::new(x, y, z),
            scale,
            (wobble(n, 0, 4) * 3.0, 0.0),
        );
    }
}
