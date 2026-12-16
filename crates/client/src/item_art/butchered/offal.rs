//! Soft organs, each its own shape and colour: liver lobes, foie gras, a
//! heart with its fat and vessels, a pair of kidneys, a tongue, a brain, a
//! heap of sweetbreads, a pair of lungs, a thyroid, scent glands and a
//! cockscomb.

use bevy::prelude::*;

use super::super::herb::kit::{Kit, wobble};
use super::Organ;
use super::shapes::{arc, curve, lump, paint};

/// Draws one of these organs; false for any other.
pub(super) fn draw(kit: &mut Kit, organ: Organ) -> bool {
    match organ {
        Organ::Liver => liver(kit, (110, 32, 30)),
        Organ::FoieGras => liver(kit, (226, 196, 150)),
        Organ::Heart => heart(kit),
        Organ::Kidneys => kidneys(kit),
        Organ::Tongue => tongue(kit),
        Organ::Brain => brain(kit),
        Organ::Sweetbreads => heap(kit, (236, 214, 190), 7),
        Organ::Lungs => lungs(kit),
        Organ::Thyroid => thyroid(kit),
        Organ::ScentGlands => heap(kit, (96, 66, 44), 3),
        Organ::Cockscomb => cockscomb(kit),
        _ => return false,
    }
    true
}

/// A liver's lobes, a big one and two smaller, glossy.
fn liver(kit: &mut Kit, colour: (u8, u8, u8)) {
    let p = paint(kit, colour, true);
    lump(kit, &p, [-0.3, 0.0, 0.0], [0.72, 0.2, 0.44], 0.25);
    lump(kit, &p, [0.45, 0.0, -0.1], [0.5, 0.17, 0.34], -0.35);
    lump(kit, &p, [0.25, 0.02, 0.28], [0.3, 0.13, 0.18], 0.4);
}

/// A heart: its body tipping to a point, a cap of fat and the cut vessels.
fn heart(kit: &mut Kit) {
    let red = paint(kit, (130, 28, 34), true);
    let fat = paint(kit, (240, 228, 200), true);
    let vessel = paint(kit, (186, 90, 92), true);
    lump(kit, &red, [-0.1, 0.0, 0.0], [0.62, 0.42, 0.5], 0.0);
    kit.cone(
        &red,
        Vec3::new(0.3, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.05),
        0.38,
    );
    lump(kit, &fat, [-0.45, 0.18, 0.0], [0.32, 0.2, 0.42], 0.0);
    for (z, r) in [(-0.18, 0.13), (0.12, 0.11), (0.3, 0.08)] {
        let from = Vec3::new(-0.6, 0.2, z);
        kit.rod(&vessel, from, from + Vec3::new(-0.35, 0.05, z * 0.4), r);
    }
}

/// A pair of kidneys, bean-shaped, side by side.
fn kidneys(kit: &mut Kit) {
    let p = paint(kit, (104, 36, 34), true);
    let fat = paint(kit, (240, 228, 200), true);
    for (x, turn) in [(-0.48, 0.3), (0.48, -0.3)] {
        let points = arc(Vec3::new(x, 0.0, 0.25), 0.36, 3.6, 5.8, 5);
        curve(kit, &p, &points, 0.27, 0.27);
        lump(kit, &fat, [x, 0.12, 0.08], [0.1, 0.1, 0.08], turn);
    }
}

/// A tongue: wide at the root, rounded at the tip, pale bumps on top.
fn tongue(kit: &mut Kit) {
    let pink = paint(kit, (200, 128, 128), true);
    let pale = paint(kit, (222, 180, 172), false);
    lump(kit, &pink, [-0.3, 0.0, 0.0], [0.7, 0.24, 0.4], 0.0);
    lump(kit, &pink, [0.45, -0.02, 0.0], [0.52, 0.18, 0.3], 0.0);
    for n in 0..8 {
        let x = -0.7 + n as f32 * 0.18;
        let z = wobble(n, 3, 1) * 0.2;
        lump(kit, &pale, [x, 0.2, z], [0.05, 0.04, 0.05], 0.0);
    }
}

/// A brain: two halves, their folds as ridges across them.
fn brain(kit: &mut Kit) {
    let p = paint(kit, (222, 170, 168), true);
    let fold = paint(kit, (196, 140, 140), false);
    for z in [-0.24, 0.24] {
        lump(kit, &p, [0.0, 0.0, z], [0.8, 0.32, 0.26], 0.0);
        for n in 0..6 {
            let x = -0.62 + n as f32 * 0.25;
            let from = Vec3::new(x, 0.24, z - 0.18);
            kit.rod(&fold, from, from + Vec3::new(0.1, 0.0, 0.36), 0.035);
        }
    }
}

/// A heap of lumpy glands.
fn heap(kit: &mut Kit, colour: (u8, u8, u8), count: usize) {
    let p = paint(kit, colour, true);
    for n in 0..count {
        let x = wobble(n, 5, 1) * 0.6;
        let z = wobble(n, 5, 2) * 0.25;
        let size = 0.24 + wobble(n, 5, 3).abs() * 0.12;
        let y = 0.08 + (0.6 - x.abs()) * 0.15;
        lump(kit, &p, [x, y, z], [size, size * 0.7, size * 0.8], x);
    }
}

/// A pair of lungs, spongy pink, on either side of the windpipe.
fn lungs(kit: &mut Kit) {
    let pink = paint(kit, (232, 150, 150), false);
    let pipe = paint(kit, (232, 214, 200), false);
    for z in [-0.26, 0.26] {
        lump(kit, &pink, [0.1, 0.0, z], [0.85, 0.28, 0.25], z * 0.6);
    }
    kit.rod(
        &pipe,
        Vec3::new(-1.0, 0.2, 0.0),
        Vec3::new(0.3, 0.2, 0.0),
        0.08,
    );
    for n in 0..5 {
        let x = -0.9 + n as f32 * 0.2;
        lump(kit, &pipe, [x, 0.2, 0.0], [0.04, 0.1, 0.1], 0.0);
    }
}

/// A thyroid: two small lobes joined across the middle.
fn thyroid(kit: &mut Kit) {
    let p = paint(kit, (150, 52, 52), true);
    for x in [-0.45, 0.45] {
        lump(kit, &p, [x, 0.0, 0.0], [0.5, 0.22, 0.38], x * 0.5);
    }
    kit.rod(
        &p,
        Vec3::new(-0.2, 0.0, 0.0),
        Vec3::new(0.2, 0.0, 0.0),
        0.14,
    );
}

/// A cockscomb: a red blade with points along its top edge.
fn cockscomb(kit: &mut Kit) {
    let red = paint(kit, (204, 30, 34), true);
    lump(kit, &red, [0.0, 0.0, 0.2], [0.9, 0.12, 0.25], 0.0);
    for n in 0..5 {
        let x = -0.7 + n as f32 * 0.35;
        let base = Vec3::new(x, 0.0, 0.0);
        kit.cone(&red, base, base + Vec3::new(0.05, 0.0, -0.45), 0.16);
    }
}
