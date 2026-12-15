//! What a known trap or its safety is drawn as: one model is built per look.

use bevy::prelude::*;
use shared::trap::{PartKind, PartState, TrapPiece};

use super::super::CELL_SIZE;
use super::super::decor::{CHEST_HEIGHT, Model, srgb};
use super::super::walls::DOOR_TOP;
use super::{overlay, part_model, safety_model, sprung};

const C: f32 = CELL_SIZE;

/// A trap's or safety's look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum TrapLook {
    /// A known hidden trap's flat red overlay on its cell, by kind (`None`:
    /// found but not identified, plain red), with a brass pip for each part
    /// of a puzzle safety known (0 for none).
    Overlay(Option<TrapPiece>, u8),
    /// A red frame round a trapped door, in a wall running east-west or not.
    Door { east_west: bool },
    /// A red frame round a trapped chest of these cells.
    Chest((u8, u8)),
    /// A trap that can be seen (caltrops, an open pit, sprung spikes) as
    /// itself.
    Seen(TrapPiece),
    /// A safety.
    Safety(SafetyLook),
    /// A puzzle's part (trap puzzles plan PR 4), On or Off.
    Part(PartKind, PartState),
}

/// The safeties with models: a sky safety has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum SafetyLook {
    Lever,
    Hole,
    HeatCatch,
    Lock,
}

/// The overlays' and frames' red.
pub(super) fn red() -> Vec3 {
    srgb(0.86, 0.08, 0.06)
}

impl TrapLook {
    /// Its model, in a frame on the ground at its place (a wall's face
    /// for a safety on a wall, +z out of it).
    pub(super) fn build(self) -> Model {
        let mut model = Model::default();
        match self {
            Self::Overlay(piece, parts) => overlay::build(&mut model, piece, parts),
            Self::Door { east_west } => {
                let (across, deep) = (C * 0.52, C * 0.16);
                let (x, z) = if east_west {
                    (across, deep)
                } else {
                    (deep, across)
                };
                cage(
                    &mut model,
                    Vec3::new(-x, 0.0, -z),
                    Vec3::new(x, DOOR_TOP, z),
                );
            }
            Self::Chest((w, h)) => {
                let over = C * 0.05;
                let half = Vec3::new(f32::from(w) * C * 0.4, 0.0, f32::from(h) * C * 0.4);
                let high = half.with_y(CHEST_HEIGHT) + Vec3::splat(over);
                cage(&mut model, -half - Vec3::new(over, 0.0, over), high);
            }
            Self::Seen(piece) => sprung::build(&mut model, piece),
            Self::Safety(safety) => safety_model::build(&mut model, safety),
            Self::Part(kind, now) => part_model::build(&mut model, kind, now),
        }
        model
    }

    /// Its outline's width: overlays and frames have none of their own.
    pub(super) fn thin(self) -> f32 {
        match self {
            Self::Seen(_) | Self::Safety(_) | Self::Part(..) => 0.6,
            _ => 0.0,
        }
    }
}

/// A box's twelve edges from `low` to `high`, red bars with no outline.
fn cage(model: &mut Model, low: Vec3, high: Vec3) {
    let w = C * 0.035;
    let red = red();
    let (xs, ys, zs) = ([low.x, high.x], [low.y, high.y], [low.z, high.z]);
    for &y in &ys {
        for &z in &zs {
            model.inlay(
                Vec3::new(low.x, y - w, z - w),
                Vec3::new(high.x, y + w, z + w),
                red,
            );
        }
        for &x in &xs {
            model.inlay(
                Vec3::new(x - w, y - w, low.z),
                Vec3::new(x + w, y + w, high.z),
                red,
            );
        }
    }
    for &x in &xs {
        for &z in &zs {
            model.inlay(
                Vec3::new(x - w, low.y, z - w),
                Vec3::new(x + w, high.y, z + w),
                red,
            );
        }
    }
}
