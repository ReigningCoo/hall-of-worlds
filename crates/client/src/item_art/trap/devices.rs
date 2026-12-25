//! Each trap's and trigger's shape, in millimetres: `Main` is iron, `Second`
//! oak and `String` hemp. The picture's plane is x and y, z towards whoever
//! looks.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::item_art::ranged::model::{Model, Stuff};

fn round(angle: f32, radius: f32) -> Vec2 {
    Vec2::new(angle.cos(), angle.sin()) * radius
}

/// A noose of cord, its end tied to a peg.
pub(super) fn snare(model: &mut Model) {
    model.hoop(Stuff::String, Vec3::new(-12.0, 18.0, 0.0), 42.0, 4.0, 4.0);
    // The slip knot, and the cord on to the peg.
    model.ball(Stuff::String, Vec3::new(18.0, -12.0, 2.0), Vec3::splat(8.0));
    let cord = [(18.0, -12.0), (30.0, -34.0), (44.0, -40.0)];
    model.rod(Stuff::String, &cord.map(|(x, y)| (Vec2::new(x, y), 4.0)));
    let peg = [
        (Vec2::new(46.0, -18.0), 7.0),
        (Vec2::new(44.0, -62.0), 6.0),
        (Vec2::new(43.0, -80.0), 1.0),
    ];
    model.rod(Stuff::Second, &peg);
}

/// Two toothed jaws lying open round a plate, with a spring at each side.
pub(super) fn jaws(model: &mut Model) {
    const TEETH: usize = 18;
    model.hoop(Stuff::Main, Vec3::ZERO, 80.0, 6.0, 5.0);
    for tooth in 0..TEETH {
        let angle = (tooth as f32 + 0.5) / TEETH as f32 * TAU;
        let (base, tip) = (round(angle, 78.0), round(angle, 54.0));
        model.cone(Stuff::Main, base.extend(4.0), tip.extend(20.0), 6.0);
    }
    for side in [-1.0, 1.0] {
        let spring = Vec3::new(side * 102.0, 0.0, 0.0);
        model.block(Stuff::Dark, spring, Vec3::new(20.0, 9.0, 5.0));
    }
    model.block(Stuff::Main, Vec3::ZERO, Vec3::new(80.0, 5.0, 3.0));
    let pan: Vec<Vec2> = (0..12)
        .map(|n| round(n as f32 / 12.0 * TAU, 24.0))
        .collect();
    model.plate(Stuff::Dark, &pan, 7.0);
}

/// Rows of spikes standing on a board.
pub(super) fn spikes(model: &mut Model) {
    let board = Vec3::new(0.0, -50.0, 0.0);
    model.block(Stuff::Second, board, Vec3::new(90.0, 9.0, 45.0));
    for (row, z) in [-26.0, 0.0, 26.0].into_iter().enumerate() {
        for n in 0..4 {
            let x = -66.0 + n as f32 * 40.0 + row as f32 * 6.0;
            let (base, tip) = (Vec3::new(x, -41.0, z), Vec3::new(x, 62.0, z));
            model.cone(Stuff::Main, base, tip, 9.0);
        }
    }
}

/// Three of them, each four points of which one always stands up.
pub(super) fn caltrops(model: &mut Model) {
    for (centre, turn) in [
        (Vec3::new(-24.0, -20.0, 0.0), 0.2),
        (Vec3::new(26.0, -16.0, 8.0), 1.1),
        (Vec3::new(2.0, 26.0, -8.0), 0.7),
    ] {
        model.ball(Stuff::Main, centre, Vec3::splat(6.0));
        model.cone(Stuff::Main, centre, centre + Vec3::Y * 34.0, 5.0);
        for leg in 0..3 {
            let flat = round(turn + leg as f32 / 3.0 * TAU, 32.0);
            let tip = centre + Vec3::new(flat.x, -12.0, flat.y);
            model.cone(Stuff::Main, centre, tip, 5.0);
        }
    }
}

/// A wooden box with three arrowheads looking out of its holes.
pub(super) fn arrows(model: &mut Model) {
    model.block(Stuff::Second, Vec3::ZERO, Vec3::new(80.0, 70.0, 30.0));
    for y in [-52.0, 52.0] {
        let band = Vec3::new(0.0, y, 0.0);
        model.block(Stuff::Main, band, Vec3::new(82.0, 7.0, 32.0));
    }
    for (x, y) in [(-42.0, 14.0), (0.0, -14.0), (42.0, 14.0)] {
        let hole: Vec<Vec2> = (0..10)
            .map(|n| Vec2::new(x, y) + round(n as f32 / 10.0 * TAU, 18.0))
            .collect();
        model.plate(Stuff::Dark, &hole, 31.0);
        let (base, tip) = (Vec3::new(x, y, 32.0), Vec3::new(x, y, 72.0));
        model.cone(Stuff::Metal, base, tip, 11.0);
    }
}

/// A net spread out, with weights at its corners.
pub(super) fn net(model: &mut Model) {
    const HALF: f32 = 80.0;
    const CORDS: usize = 5;
    for n in 0..=CORDS {
        let at = HALF * (n as f32 / CORDS as f32 * 2.0 - 1.0);
        // The outside cords are thicker, and the rest sag a little.
        let (thick, sag) = match n == 0 || n == CORDS {
            true => (5.0, 0.0),
            false => (3.0, 8.0),
        };
        let down = [
            (Vec2::new(at, HALF), thick),
            (Vec2::new(at + sag, 0.0), thick),
            (Vec2::new(at, -HALF), thick),
        ];
        model.rod(Stuff::String, &down);
        model.rod(
            Stuff::String,
            &down.map(|(at, r)| (Vec2::new(at.y, at.x - r), r)),
        );
    }
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let corner = Vec3::new(x, y, 0.0) * HALF;
        model.ball(Stuff::Dark, corner, Vec3::splat(13.0));
    }
}

/// A heavy log with banded ends, slung from a rope.
pub(super) fn deadfall(model: &mut Model) {
    let (left, right) = (Vec3::new(-90.0, -70.0, 0.0), Vec3::new(90.0, -70.0, 0.0));
    model.bar(Stuff::Second, left, right, 44.0);
    for x in [-62.0, 62.0] {
        let (from, to) = (
            Vec3::new(x - 9.0, -70.0, 0.0),
            Vec3::new(x + 9.0, -70.0, 0.0),
        );
        model.bar(Stuff::Main, from, to, 48.0);
        let rope = [(Vec2::new(x, -24.0), 5.0), (Vec2::new(0.0, 90.0), 5.0)];
        model.rod(Stuff::String, &rope);
    }
    model.hoop(Stuff::String, Vec3::new(0.0, 112.0, 0.0), 20.0, 5.0, 5.0);
}

/// A bellows-like bladder of spores, tied at its neck.
pub(super) fn gas(model: &mut Model) {
    let bladder = Vec3::new(0.0, -14.0, 0.0);
    model.ball(Stuff::Leather, bladder, Vec3::new(44.0, 40.0, 40.0));
    let neck = [
        (Vec2::new(0.0, 18.0), 16.0),
        (Vec2::new(0.0, 32.0), 9.0),
        (Vec2::new(0.0, 52.0), 15.0),
    ];
    model.rod(Stuff::Leather, &neck);
    let (from, to) = (Vec3::new(0.0, 29.0, 0.0), Vec3::new(0.0, 36.0, 0.0));
    model.bar(Stuff::String, from, to, 12.0);
    // Spores caught on it.
    for (x, y) in [(-18.0, -4.0), (8.0, -22.0), (20.0, 2.0), (-8.0, -36.0)] {
        model.ball(Stuff::Light, Vec3::new(x, y, 36.0), Vec3::splat(4.5));
    }
}

/// A small bell on a string.
pub(super) fn alarm(model: &mut Model) {
    let bell = [
        (Vec2::new(0.0, 22.0), 6.0),
        (Vec2::new(0.0, 14.0), 18.0),
        (Vec2::new(0.0, -14.0), 24.0),
        (Vec2::new(0.0, -32.0), 38.0),
    ];
    model.rod(Stuff::Main, &bell);
    model.ball(Stuff::Dark, Vec3::new(0.0, -38.0, 0.0), Vec3::splat(9.0));
    model.hoop(Stuff::Main, Vec3::new(0.0, 28.0, 0.0), 8.0, 3.0, 3.0);
    let string = [
        (-60.0, 46.0),
        (-26.0, 32.0),
        (0.0, 30.0),
        (26.0, 32.0),
        (60.0, 46.0),
    ];
    model.rod(Stuff::String, &string.map(|(x, y)| (Vec2::new(x, y), 3.0)));
}

/// A needle on a coiled spring.
pub(super) fn needle(model: &mut Model) {
    let base = Vec3::new(0.0, -48.0, 0.0);
    model.block(Stuff::Second, base, Vec3::new(26.0, 8.0, 14.0));
    for coil in 0..4 {
        let y = -34.0 + coil as f32 * 10.0;
        let (from, to) = (Vec3::new(-14.0, y, 0.0), Vec3::new(14.0, y + 5.0, 0.0));
        model.bar(Stuff::Main, from, to, 4.0);
    }
    model.cone(
        Stuff::Main,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 66.0, 0.0),
        6.0,
    );
}

/// A coil of thin wire between two pegs.
pub(super) fn tripwire(model: &mut Model) {
    for (n, radius) in [30.0, 25.0, 20.0].into_iter().enumerate() {
        let centre = Vec3::new(0.0, 6.0, n as f32 * 3.0);
        model.hoop(Stuff::Main, centre, radius, 2.0, 2.0);
    }
    for side in [-1.0, 1.0] {
        let x = side * 46.0;
        let peg = [
            (Vec2::new(x, 40.0), 6.0),
            (Vec2::new(x, -30.0), 6.0),
            (Vec2::new(x, -50.0), 1.0),
        ];
        model.rod(Stuff::Second, &peg);
        let wire = [
            (Vec2::new(side * 28.0, 12.0), 2.0),
            (Vec2::new(x, 28.0), 2.0),
        ];
        model.rod(Stuff::Main, &wire);
    }
}

/// A square plate standing proud of its frame.
pub(super) fn plate(model: &mut Model) {
    model.block(Stuff::Dark, Vec3::ZERO, Vec3::new(80.0, 80.0, 8.0));
    model.block(Stuff::Main, Vec3::Z * 12.0, Vec3::new(66.0, 66.0, 8.0));
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let rivet = Vec3::new(x * 52.0, y * 52.0, 20.0);
        model.ball(Stuff::Dark, rivet, Vec3::splat(6.0));
    }
}
