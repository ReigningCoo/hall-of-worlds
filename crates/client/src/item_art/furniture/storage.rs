//! Beds, chests, wardrobes, crates, barrels, candles and racks as pictures.

use bevy::prelude::*;
use shared::bottle_rack::{BottleRack, BottleRackKind};
use shared::furniture::Barrel;

use super::CELL;
use super::tables::{four_legs, leg, top};
use crate::item_art::ranged::model::{Model, Stuff};

/// A bed: a frame on legs, a linen mattress and pillow, a tall headboard at
/// -x and a low footboard.
pub(super) fn bed(model: &mut Model, length: f32, width: f32) {
    let frame = 250.0;
    four_legs(model, length - 100.0, width - 100.0, frame);
    let rails = Vec3::new(length / 2.0 - 80.0, 40.0, width / 2.0 - 80.0);
    model.block(Stuff::Main, Vec3::new(0.0, frame, 0.0), rails);
    let mattress = Vec3::new(length / 2.0 - 120.0, 60.0, width / 2.0 - 110.0);
    model.block(Stuff::String, Vec3::new(0.0, frame + 100.0, 0.0), mattress);
    let pillow = Vec3::new(120.0, 40.0, width / 2.0 - 180.0);
    let head = -length / 2.0 + 100.0;
    model.block(
        Stuff::String,
        Vec3::new(head + 160.0, frame + 190.0, 0.0),
        pillow,
    );
    let board = |tall: f32| Vec3::new(25.0, tall / 2.0, width / 2.0 - 60.0);
    model.block(Stuff::Main, Vec3::new(head, 450.0, 0.0), board(900.0));
    model.block(Stuff::Main, Vec3::new(-head, 250.0, 0.0), board(500.0));
}

/// A pet's basket (companions plan PR 5): a low wicker tub round a cushion.
pub(super) fn basket(model: &mut Model) {
    let (half, high) = (380.0, 90.0);
    model.block(
        Stuff::Main,
        Vec3::new(0.0, high, 0.0),
        Vec3::new(half, high, half * 0.8),
    );
    let cushion = Vec3::new(half - 60.0, 30.0, half * 0.8 - 60.0);
    model.block(
        Stuff::String,
        Vec3::new(0.0, high * 2.0 + 10.0, 0.0),
        cushion,
    );
}

/// A chest with its lid shut, iron straps and a lock.
pub(super) fn chest(model: &mut Model, length: f32) {
    let (high, deep) = (420.0, 520.0);
    let body = Vec3::new(length / 2.0 - 80.0, high / 2.0, deep / 2.0);
    model.block(Stuff::Main, Vec3::new(0.0, high / 2.0, 0.0), body);
    let lid = Vec3::new(length / 2.0 - 70.0, 30.0, deep / 2.0 + 10.0);
    model.block(Stuff::Main, Vec3::new(0.0, high + 30.0, 0.0), lid);
    for x in [-length / 4.0, length / 4.0] {
        let strap = Vec3::new(25.0, high / 2.0 + 30.0, deep / 2.0 + 12.0);
        model.block(Stuff::Metal, Vec3::new(x, high / 2.0 + 20.0, 0.0), strap);
    }
    let lock = Vec3::new(40.0, 50.0, 15.0);
    model.block(
        Stuff::Metal,
        Vec3::new(0.0, high - 40.0, deep / 2.0 + 10.0),
        lock,
    );
}

/// A wardrobe on a plinth with a cornice, a door a cell.
pub(super) fn wardrobe(model: &mut Model, length: f32) {
    let (high, deep) = (1800.0, 550.0);
    let body = Vec3::new(length / 2.0 - 80.0, high / 2.0, deep / 2.0);
    model.block(Stuff::Main, Vec3::new(0.0, high / 2.0 + 60.0, 0.0), body);
    let cornice = Vec3::new(length / 2.0 - 50.0, 40.0, deep / 2.0 + 30.0);
    model.block(Stuff::Main, Vec3::new(0.0, high + 80.0, 0.0), cornice);
    let doors = (length / CELL).round().max(1.0) as usize;
    for door in 0..doors {
        let x = -length / 2.0 + CELL * (door as f32 + 0.5);
        let panel = Vec3::new(CELL / 2.0 - 160.0, high / 2.0 - 120.0, 12.0);
        model.block(
            Stuff::Dark,
            Vec3::new(x, high / 2.0 + 60.0, deep / 2.0 + 5.0),
            panel,
        );
    }
}

/// Crates stacked, one on another.
pub(super) fn crates(model: &mut Model, count: u8) {
    let side = 450.0;
    for n in 0..count {
        let x = if n % 2 == 0 { -60.0 } else { 60.0 };
        let y = side / 2.0 + f32::from(n) * side;
        model.block(Stuff::Main, Vec3::new(x, y, 0.0), Vec3::splat(side / 2.0));
        let band = Vec3::new(side / 2.0 + 8.0, 25.0, side / 2.0 + 8.0);
        model.block(Stuff::Dark, Vec3::new(x, y, 0.0), band);
    }
}

/// A barrel standing on end, bellied and iron-hooped; a round board on a
/// topped one.
pub(super) fn barrel(model: &mut Model, barrel: Barrel) {
    let high = 0.39 * CELL;
    let at = |y: f32, r: f32| (Vec3::new(0.0, y, 0.0), r);
    model.tube(
        Stuff::Main,
        &[at(0.0, 220.0), at(high / 2.0, 260.0), at(high, 220.0)],
    );
    for y in [high * 0.15, high * 0.85] {
        model.tube(Stuff::Metal, &[at(y - 12.0, 245.0), at(y + 12.0, 245.0)]);
    }
    if barrel == Barrel::Topped {
        model.tube(Stuff::Main, &[at(high, 340.0), at(high + 30.0, 340.0)]);
    }
}

/// Candles: a turned candlestick each (three branches for a candelabrum).
pub(super) fn candles(model: &mut Model, count: u8) {
    let at = |x: f32, y: f32, r: f32| (Vec3::new(x, y, 0.0), r);
    let stick = |model: &mut Model, x: f32| {
        model.tube(
            Stuff::Main,
            &[
                at(x, 0.0, 45.0),
                at(x, 20.0, 40.0),
                at(x, 30.0, 12.0),
                at(x, 150.0, 14.0),
            ],
        );
        model.tube(Stuff::String, &[at(x, 150.0, 12.0), at(x, 260.0, 12.0)]);
    };
    match count {
        1 => stick(model, 0.0),
        2 => {
            stick(model, -70.0);
            stick(model, 70.0);
        }
        _ => {
            stick(model, 0.0);
            for x in [-110.0, 110.0] {
                model.bar(
                    Stuff::Main,
                    Vec3::new(0.0, 110.0, 0.0),
                    Vec3::new(x, 130.0, 0.0),
                    10.0,
                );
                model.tube(Stuff::String, &[at(x, 130.0, 12.0), at(x, 230.0, 12.0)]);
            }
        }
    }
}

/// A cask rack: two low rails on posts, along its length.
pub(super) fn cask_rack(model: &mut Model, length: f32) {
    for z in [-220.0, 220.0] {
        let rail = Vec3::new(length / 2.0 - 60.0, 35.0, 40.0);
        model.block(Stuff::Main, Vec3::new(0.0, 160.0, z), rail);
        for x in [-length / 2.0 + 90.0, length / 2.0 - 90.0] {
            leg(model, (x, z), 160.0);
        }
    }
}

/// A wine rack (a tall frame with slats crossing) or a spirit rack (three
/// steps between two cheeks).
pub(super) fn bottle_rack(model: &mut Model, rack: BottleRack, length: f32) {
    if rack.kind == BottleRackKind::Spirit {
        for step in 0..3 {
            let y = 40.0 + 80.0 * step as f32;
            let z = 120.0 - 100.0 * step as f32;
            let half = Vec3::new(length / 2.0 - 80.0, 40.0 + 40.0 * step as f32, 50.0);
            model.block(Stuff::Main, Vec3::new(0.0, y, z), half);
        }
        return;
    }
    let high = 0.92 * CELL;
    let back = Vec3::new(length / 2.0 - 60.0, high / 2.0, 15.0);
    model.block(Stuff::Main, Vec3::new(0.0, high / 2.0, -150.0), back);
    for x in [-length / 2.0 + 60.0, length / 2.0 - 60.0] {
        model.block(
            Stuff::Main,
            Vec3::new(x, high / 2.0, 0.0),
            Vec3::new(20.0, high / 2.0, 160.0),
        );
    }
    top(model, length, 400.0, high + 30.0);
    // Slats crossing corner to corner, a pair to each cell.
    let cells = (length / CELL).round().max(1.0) as usize;
    for cell in 0..cells {
        let left = -length / 2.0 + CELL * cell as f32 + 80.0;
        let right = left + CELL - 160.0;
        let (low, up) = (
            Vec3::new(0.0, 60.0, 100.0),
            Vec3::new(0.0, high - 60.0, 100.0),
        );
        model.bar(
            Stuff::Main,
            low + Vec3::X * left,
            up + Vec3::X * right,
            14.0,
        );
        model.bar(
            Stuff::Main,
            low + Vec3::X * right,
            up + Vec3::X * left,
            14.0,
        );
    }
}
