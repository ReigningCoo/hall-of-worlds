//! How grass looks where it grows: mostly the colour of the ground it stands
//! on (owner: similar, not exact), tinted a little greener where wet and warm,
//! towards straw where dry and brownish where cold; taller where lush.

use bevy::prelude::*;
use shared::climate::ClimateSample;

use super::super::outdoor_ground::GroundKind;

/// A field's look: its blades' usual height (cells) and tip colour (linear).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    pub height: f32,
    pub tip: Vec3,
}

/// Tip colours on screen (sRGB): lush, dry and cold grass.
const GREEN: [f32; 3] = [0.30, 0.50, 0.14];
const STRAW: [f32; 3] = [0.66, 0.58, 0.32];
const TUNDRA: [f32; 3] = [0.46, 0.40, 0.24];

/// Blades' height (cells): the shortest, and how much the lushest adds.
const SHORTEST: f32 = 0.12;
const LUSH_ADDS: f32 = 0.16;

/// How much of a tip's colour is the climate's, the rest the ground's.
const CLIMATE_TINT: f32 = 0.3;

/// Roots a little darker than the ground, tips a little lighter.
const ROOT_SHADE: f32 = 0.8;
const TIP_SHADE: f32 = 1.15;

fn linear(srgb: [f32; 3]) -> Vec3 {
    let linear = Color::srgb(srgb[0], srgb[1], srgb[2]).to_linear();
    Vec3::new(linear.red, linear.green, linear.blue)
}

fn smoothstep(from: f64, to: f64, value: f64) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

impl Look {
    /// The look of grass in this climate.
    pub(super) fn of(climate: ClimateSample) -> Self {
        let wet = smoothstep(0.2, 0.6, climate.moisture);
        let warm = smoothstep(0.1, 0.45, climate.temperature);
        let dry = 1.0 - smoothstep(0.08, 0.3, climate.moisture);
        let cold = 1.0 - smoothstep(0.08, 0.25, climate.temperature);
        let lush = wet * warm;
        let tip = linear(GREEN)
            .lerp(linear(STRAW), dry)
            .lerp(linear(TUNDRA), cold * (1.0 - dry));
        Self {
            height: SHORTEST + LUSH_ADDS * lush * (1.0 - 0.5 * dry),
            tip,
        }
    }

    /// A blade's root and tip colours on ground `kind`: the ground's, the
    /// tip tinted a little by the climate.
    pub(super) fn colours(&self, kind: GroundKind) -> (Vec3, Vec3) {
        let ground = linear(ground_colour(kind));
        let tip = ground.lerp(self.tip, CLIMATE_TINT) * TIP_SHADE;
        (ground * ROOT_SHADE, tip)
    }
}

/// Each ground kind's colour: its picture's average (sRGB, averaged in
/// linear light).
fn ground_colour(kind: GroundKind) -> [f32; 3] {
    match kind {
        GroundKind::SparseGrass => [0.27, 0.20, 0.07],
        GroundKind::LeafyGrass => [0.44, 0.38, 0.26],
        GroundKind::ForestFloor => [0.55, 0.44, 0.30],
        GroundKind::ForestLeaves => [0.37, 0.29, 0.16],
        GroundKind::Conifer => [0.36, 0.31, 0.24],
        GroundKind::Withered => [0.54, 0.47, 0.39],
        GroundKind::Dry => [0.28, 0.25, 0.22],
        GroundKind::Mud => [0.25, 0.22, 0.18],
        _ => [0.33, 0.27, 0.18],
    }
}
