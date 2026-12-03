//! Seats as pictures: chairs and stools, benches and settles, their front
//! towards the camera (+z), their back at -z.

use bevy::prelude::*;
use shared::furniture::{BenchStyle, ChairStyle};

use super::CELL;
use super::tables::four_legs;
use crate::item_art::ranged::model::{Model, Stuff};

/// How high a seat is; a bar stool's.
const SEAT: f32 = 0.24 * CELL;
const BAR_SEAT: f32 = 0.38 * CELL;
/// A seat's depth front to back.
const SEAT_DEEP: f32 = 450.0;

/// A seat board `length` wide at `height`, on four legs.
fn seat(model: &mut Model, length: f32, height: f32) {
    let half = Vec3::new(length / 2.0 - 60.0, 20.0, SEAT_DEEP / 2.0);
    model.block(Stuff::Main, Vec3::new(0.0, height, 0.0), half);
    four_legs(model, length - 40.0, SEAT_DEEP + 120.0, height - 20.0);
}

/// A back `length` wide rising `tall` over a seat at `height`.
fn back(model: &mut Model, length: f32, height: f32, tall: f32) {
    let z = -SEAT_DEEP / 2.0;
    let half = Vec3::new(length / 2.0 - 70.0, tall / 2.0, 20.0);
    model.block(Stuff::Main, Vec3::new(0.0, height + tall / 2.0, z), half);
}

/// A chair by its style, with arms on posts if it has them.
pub(super) fn chair(model: &mut Model, style: ChairStyle, arms: bool) {
    let width = 500.0;
    let height = match style {
        ChairStyle::BarStool => BAR_SEAT,
        _ => SEAT,
    };
    seat(model, width, height);
    match style {
        ChairStyle::Stool | ChairStyle::BarStool | ChairStyle::StoneBlock => {}
        ChairStyle::BackStool => back(model, width, height, 220.0),
        _ => back(model, width, height, 480.0),
    }
    if style == ChairStyle::BarStool {
        // A foot ring.
        let ring = Vec3::new(width / 2.0 - 60.0, 12.0, SEAT_DEEP / 2.0 + 20.0);
        model.block(Stuff::Main, Vec3::new(0.0, height * 0.35, 0.0), ring);
    }
    if arms {
        for x in [-width / 2.0 + 50.0, width / 2.0 - 50.0] {
            let rest = Vec3::new(25.0, 20.0, SEAT_DEEP / 2.0);
            model.block(Stuff::Main, Vec3::new(x, height + 220.0, 0.0), rest);
            let post = Vec3::new(20.0, 110.0, 20.0);
            model.block(
                Stuff::Main,
                Vec3::new(x, height + 110.0, SEAT_DEEP / 2.0 - 30.0),
                post,
            );
        }
    }
}

/// A bench `length` long by its style: a settle boxed in with a tall back.
pub(super) fn bench(model: &mut Model, style: BenchStyle, length: f32) {
    seat(model, length, SEAT);
    if style != BenchStyle::Settle {
        return;
    }
    back(model, length, SEAT, 0.8 * CELL - SEAT);
    let front = Vec3::new(length / 2.0 - 60.0, SEAT / 2.0, 20.0);
    model.block(
        Stuff::Main,
        Vec3::new(0.0, SEAT / 2.0, SEAT_DEEP / 2.0),
        front,
    );
    for x in [-length / 2.0 + 60.0, length / 2.0 - 60.0] {
        let end = Vec3::new(20.0, SEAT, SEAT_DEEP / 2.0);
        model.block(Stuff::Main, Vec3::new(x, SEAT, 0.0), end);
    }
}
