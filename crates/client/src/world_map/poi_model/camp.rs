//! A bandit camp from the world map: its tents in a ring round the campfire,
//! on trodden earth, a few crates between.

use bevy::prelude::*;

use super::{EARTH, MOSS, PoiModel, RED_ROOF, WOOD, circle, hashed, rectangle};

/// Tents' cloth: red, blue or green, as the lone tents.
const CLOTHS: [[u8; 3]; 3] = [RED_ROOF, [58, 84, 164], MOSS];

/// The fire's flames and the stones round it.
const FLAME: [u8; 3] = [236, 128, 40];
const HEARTH: [u8; 3] = [96, 92, 88];

/// How far the tents stand from the fire, and how big each is.
const RING: f32 = 4.6;
const TENT: f32 = 1.3;

/// The camp: `tents` tents (at least two) round its fire.
pub(super) fn camp(model: &mut PoiModel, tents: u8, variety: u64) {
    let mut number = variety;
    model.prism(
        Vec2::ZERO,
        &circle(Vec2::splat(7.0), 24),
        (0.0, 0.06),
        EARTH,
    );
    model.prism(
        Vec2::ZERO,
        &circle(Vec2::splat(0.8), 10),
        (0.06, 0.22),
        HEARTH,
    );
    model.cone(Vec2::ZERO, &circle(Vec2::splat(0.5), 6), 0.22, 0.9, FLAME);
    let count = usize::from(tents.max(2));
    let turn = hashed(&mut number) * std::f32::consts::TAU;
    for tent in 0..count {
        let angle = turn + tent as f32 * std::f32::consts::TAU / count as f32;
        let at = Vec2::from_angle(angle) * RING;
        let cloth = CLOTHS[(hashed(&mut number) * 3.0) as usize % 3];
        let size = TENT * (0.85 + 0.3 * hashed(&mut number));
        model.cone(at, &circle(Vec2::splat(size), 8), 0.06, size * 1.4, cloth);
        // A crate between this tent and the next.
        if hashed(&mut number) < 0.6 {
            let between = angle + std::f32::consts::PI / count as f32;
            let spot = Vec2::from_angle(between) * (RING - 0.4);
            model.prism(spot, &rectangle(Vec2::splat(0.35)), (0.06, 0.6), WOOD);
        }
    }
}
