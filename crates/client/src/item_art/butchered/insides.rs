//! Hollow organs: a sheet of honeycomb tripe, a rennet stomach, a gizzard, a
//! bile sac, a bladder and coiled intestines.

use bevy::prelude::*;

use super::super::herb::kit::Kit;
use super::Organ;
use super::shapes::{curve, lump, paint};

/// Draws one of these organs; false for any other.
pub(super) fn draw(kit: &mut Kit, organ: Organ) -> bool {
    match organ {
        Organ::Tripe => tripe(kit),
        Organ::RennetStomach => sac(kit, (226, 208, 186), false),
        Organ::Gizzard => gizzard(kit),
        Organ::Bile => sac(kit, (88, 124, 44), true),
        Organ::Bladder => bladder(kit),
        Organ::Intestines => intestines(kit),
        _ => return false,
    }
    true
}

/// A folded sheet of tripe, its honeycomb as a grid of pits.
fn tripe(kit: &mut Kit) {
    let pale = paint(kit, (238, 232, 212), false);
    let pit = paint(kit, (204, 194, 168), false);
    let sheet = Cuboid::new(1.9, 0.12, 0.9).mesh().build();
    kit.mesh(sheet, &pale, Transform::from_xyz(0.0, 0.0, 0.0));
    let flap = Cuboid::new(1.9, 0.1, 0.3).mesh().build();
    kit.mesh(flap, &pale, Transform::from_xyz(0.0, 0.1, 0.32));
    for row in 0..3 {
        for col in 0..8 {
            let shift = if row % 2 == 0 { 0.0 } else { 0.11 };
            let x = -0.8 + col as f32 * 0.22 + shift;
            let z = -0.36 + row as f32 * 0.17;
            lump(kit, &pit, [x, 0.06, z], [0.07, 0.02, 0.06], 0.0);
        }
    }
}

/// A pear-shaped sac with its neck, `shiny` when wet.
fn sac(kit: &mut Kit, colour: (u8, u8, u8), shiny: bool) {
    let p = paint(kit, colour, shiny);
    lump(kit, &p, [-0.25, 0.0, 0.0], [0.65, 0.38, 0.45], 0.0);
    kit.cone(
        &p,
        Vec3::new(0.2, 0.0, 0.0),
        Vec3::new(0.95, 0.0, -0.1),
        0.34,
    );
    kit.rod(
        &p,
        Vec3::new(0.8, 0.0, -0.08),
        Vec3::new(1.05, 0.0, -0.18),
        0.07,
    );
}

/// A gizzard: two thick round muscles, the silvery skin between.
fn gizzard(kit: &mut Kit) {
    let red = paint(kit, (124, 42, 42), true);
    let silver = paint(kit, (206, 204, 194), true);
    for x in [-0.42, 0.42] {
        lump(kit, &red, [x, 0.0, 0.0], [0.5, 0.32, 0.45], 0.0);
    }
    lump(kit, &silver, [0.0, 0.08, 0.0], [0.26, 0.26, 0.4], 0.0);
}

/// A bladder blown up, its neck tied with string.
fn bladder(kit: &mut Kit) {
    let skin = paint(kit, (232, 216, 188), true);
    let string = paint(kit, (180, 150, 110), false);
    lump(kit, &skin, [-0.2, 0.0, 0.0], [0.75, 0.42, 0.45], 0.0);
    kit.rod(
        &skin,
        Vec3::new(0.5, 0.0, 0.0),
        Vec3::new(0.95, 0.0, 0.0),
        0.1,
    );
    let tie = Vec3::new(0.7, 0.0, 0.0);
    kit.rod(&string, tie - Vec3::X * 0.03, tie + Vec3::X * 0.03, 0.13);
}

/// Intestines in a coil, round and round to the middle.
fn intestines(kit: &mut Kit) {
    let pink = paint(kit, (222, 164, 152), true);
    let points: Vec<Vec3> = (0..=40)
        .map(|n| {
            let a = n as f32 * 0.42;
            let r = 0.95 - n as f32 * 0.02;
            Vec3::new(a.cos() * r, 0.1 + n as f32 * 0.004, a.sin() * r * 0.5)
        })
        .collect();
    curve(kit, &pink, &points, 0.12, 0.12);
}
