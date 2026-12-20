//! The blades of grass in a chunk of cells, each worked out from a hash of
//! its cell alone, so the same blades grow whichever chunks are built first:
//! where it stands, its clump, height, lean, width and colours, and its rank,
//! which Low and distance thinning both go by.

use std::collections::BTreeSet;

use bevy::prelude::*;
use shared::rng::Seed;

use super::super::outdoor_ground::GroundKind;
use super::clumps::{Clump, nearest_clump};
use super::look::Look;
use super::place::{Fill, beside_plants, clear_of_trunk};

/// For each cell's blades.
const BLADES: Seed = Seed::new(0x626c_6164_6573);

/// Blades a full cell has on High; Low keeps about half of them (owner: at
/// least twice the first 24).
pub(super) const HIGH_PER_CELL: usize = 48;

/// How far a tuft's blades stand from its clump, in cells.
const TUFT_SPREAD: f32 = 0.16;

/// A blade's width at the root, in cells.
const WIDTH: f32 = 0.05;

/// One blade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Blade {
    pub cell: (i64, i64),
    /// From its cell's middle, in cells.
    pub offset: (f32, f32),
    /// In cells.
    pub height: f32,
    pub width: f32,
    /// Which way it leans, in radians, and how far (a share of its height).
    pub lean: f32,
    pub bend: f32,
    /// 0 to 1: blades over the share kept at a distance are left out.
    pub rank: f32,
    /// Linear colours at the root and the tip.
    pub root: Vec3,
    pub tip: Vec3,
}

/// What a cell's blades grow from.
#[derive(Clone, Copy, Debug)]
pub(super) struct CellGrass {
    pub fill: Fill,
    pub kind: GroundKind,
    pub look: Look,
    /// A wild tree stands in it.
    pub tree: bool,
}

/// The blades of cell `at`, `keep` the share of High's drawn (1 High, about
/// 0.5 Low), staying clear of `plants`.
pub(super) fn cell_blades(
    at: (i64, i64),
    grass: CellGrass,
    keep: f32,
    plants: &BTreeSet<(i64, i64)>,
    clumps: impl Fn(i64, i64) -> [Clump; 3] + Copy,
    out: &mut Vec<Blade>,
) {
    let kept = grass.fill.share * keep;
    if kept <= 0.0 {
        return;
    }
    let mut rng = Seed::new(BLADES.at(&[at.0, at.1])).rng();
    let mut roll = |from: f64, to: f64| rng.range_f64(from, to) as f32;
    let tuft = clumps(at.0, at.1)[0];
    let (root, tip) = grass.look.colours(grass.kind);
    for _ in 0..HIGH_PER_CELL {
        // Every roll made whether the blade is kept or not, so each blade is
        // the same whatever is kept.
        let rank = roll(0.0, 1.0);
        let (across, down) = (roll(-0.5, 0.5), roll(-0.5, 0.5));
        let (angle, reach) = (roll(0.0, std::f64::consts::TAU), roll(0.0, 1.0));
        let (tall, turn, bend, wide, tint) = (
            roll(0.8, 1.2),
            roll(-0.5, 0.5),
            roll(0.35, 0.7),
            roll(0.8, 1.2),
            roll(0.92, 1.08),
        );
        if rank >= kept {
            continue;
        }
        let offset = if grass.fill.tuft {
            let reach = reach.sqrt() * TUFT_SPREAD;
            (
                (tuft.at.0 + angle.cos() * reach).clamp(-0.5, 0.5),
                (tuft.at.1 + angle.sin() * reach).clamp(-0.5, 0.5),
            )
        } else {
            (across, down)
        };
        if grass.tree && !clear_of_trunk(at, offset) {
            continue;
        }
        let Some(near_plants) = beside_plants(plants, at, offset) else {
            continue;
        };
        let clump = if grass.fill.tuft {
            tuft
        } else {
            nearest_clump(clumps, at, offset)
        };
        out.push(Blade {
            cell: at,
            offset,
            height: grass.look.height * clump.height * tall * near_plants,
            width: WIDTH * wide,
            lean: clump.lean + turn,
            bend,
            rank: rank / kept,
            root: root * clump.shade,
            tip: tip * clump.shade * tint,
        });
    }
}
