//! One soft patch: a rectangle as dark as it gets, fading out over a margin
//! round it, and the patches each thing standing on the ground has. Sizes are
//! in cells.

use bevy::prelude::*;

use super::super::CELL_SIZE;
use crate::common::GroundShade;

/// How dark a patch is in its middle: under a trunk, bag or creature, under a
/// crown, under low plants, and under a block.
pub(super) const FOOT: f32 = 0.75;
const CROWN: f32 = 0.5;
const LEAVES: f32 = 0.5;
const BLOCK: f32 = 0.7;

/// How dark burn marks are at their most, round their middle and along the
/// streaks out of it, and how many streaks there are.
const BURN: f32 = 0.85;
const STREAK: f32 = 0.55;
const STREAKS: u32 = 9;

/// How far a foot's patch fades out past it.
const FOOT_SOFT: f32 = 0.25;
/// How far a block's does.
pub(super) const BLOCK_SOFT: f32 = 0.35;

/// A soft dark patch lying on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Patch {
    /// Its middle, in cells from the drawing origin.
    pub(super) middle: Vec2,
    /// Half the size of its dark middle: nothing for one fading all the way
    /// from its middle.
    pub(super) half: Vec2,
    /// How far round that it fades out.
    pub(super) soft: f32,
    /// Which way its own `x` runs (a unit vector).
    pub(super) along: Vec2,
    /// How dark it is, 0 to 1.
    pub(super) dark: f32,
    /// Only on ground under the sky: a crown over a roof doesn't darken the
    /// room under it.
    pub(super) outdoors: bool,
}

impl Patch {
    /// A round one under something `radius` wide, reaching `soft` past it:
    /// with no dark rectangle, only the round picture, so it has no corners.
    pub(super) fn round(middle: Vec2, radius: f32, soft: f32, dark: f32) -> Self {
        Self::wide(middle, radius + soft, dark)
    }

    /// A square one, `soft` past `half` its size.
    pub(super) fn block(middle: Vec2, half: Vec2, soft: f32, dark: f32) -> Self {
        Self {
            middle,
            half,
            soft,
            along: Vec2::X,
            dark,
            outdoors: false,
        }
    }

    /// Fading all the way from its middle out to `reach`.
    fn wide(middle: Vec2, reach: f32, dark: f32) -> Self {
        Self::block(middle, Vec2::ZERO, reach, dark)
    }
}

/// The patches of something standing at `place`, whose mesh (if it goes by
/// one) reaches between the corners `low` and `high` in its own space.
pub(super) fn patches_of(
    shade: &GroundShade,
    place: &Transform,
    (low, high): (Vec3, Vec3),
) -> Vec<Patch> {
    let foot = place.translation.xz() / CELL_SIZE;
    match shade {
        GroundShade::Tree { trunk, crown } => {
            let (trunk, crown) = (trunk / CELL_SIZE, crown / CELL_SIZE);
            let mut patches = vec![Patch::round(foot, trunk, trunk + FOOT_SOFT, FOOT)];
            if crown > 0.0 {
                patches.push(Patch {
                    outdoors: true,
                    ..Patch::wide(foot, crown, CROWN)
                });
            }
            patches
        }
        GroundShade::Round { radius } => {
            vec![Patch::round(foot, radius / CELL_SIZE, FOOT_SOFT, FOOT)]
        }
        GroundShade::Leaves(_) => {
            let (middle, half) = footprint(place, low, high);
            vec![Patch::wide(middle, half.max_element() * 1.15, LEAVES)]
        }
        GroundShade::Block(_) => {
            let (middle, half) = footprint(place, low, high);
            let inner = (half - BLOCK_SOFT * 0.3).max(Vec2::ZERO);
            vec![Patch::block(middle, inner, BLOCK_SOFT, BLOCK)]
        }
        GroundShade::Burn { reach, dark } => burn_marks(foot, reach / CELL_SIZE, *dark),
    }
}

/// A burnt patch round `middle`, with streaks of different lengths out of it.
fn burn_marks(middle: Vec2, reach: f32, dark: f32) -> Vec<Patch> {
    let mut patches = vec![Patch::wide(middle, reach * 0.65, BURN * dark)];
    for i in 0..STREAKS {
        // Uneven, but the same every time.
        let uneven = (i * 5 % STREAKS) as f32 / STREAKS as f32;
        let turn = (i as f32 + uneven * 0.6) / STREAKS as f32 * std::f32::consts::TAU;
        let along = Vec2::from_angle(turn);
        let soft = 0.2 + 0.1 * uneven;
        let end = reach * (0.7 + 0.3 * uneven) - soft;
        patches.push(Patch {
            half: Vec2::new(end / 2.0, 0.0),
            along,
            ..Patch::block(middle + along * end / 2.0, Vec2::ZERO, soft, STREAK * dark)
        });
    }
    patches
}

/// The middle and half the size, in cells, of the ground a box from `low` to
/// `high` stands over at `place`.
fn footprint(place: &Transform, low: Vec3, high: Vec3) -> (Vec2, Vec2) {
    let middle = place.transform_point((low + high) / 2.0);
    let turned = Mat3::from_quat(place.rotation).abs();
    let half = turned * ((high - low) / 2.0 * place.scale.abs());
    (middle.xz() / CELL_SIZE, half.xz() / CELL_SIZE)
}

#[cfg(test)]
mod tests;
