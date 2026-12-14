//! Safeties' models, standing on a wall's face (+z out of it, y from the
//! floor in front): a lever, a hole in a stone plate, a copper heat catch;
//! a lock as a padlock lying on its trap's cell.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::super::CELL_SIZE;
use super::super::decor::{Model, srgb};
use super::look::SafetyLook;

const C: f32 = CELL_SIZE;

/// How high a wall safety's middle is.
pub(super) const WALL_HEIGHT: f32 = C * 0.5;

pub(super) fn build(model: &mut Model, safety: SafetyLook) {
    let iron = srgb(0.32, 0.32, 0.34);
    let mid = WALL_HEIGHT;
    match safety {
        SafetyLook::Lever => {
            let plate = (
                Vec3::new(-0.07 * C, mid - 0.1 * C, 0.0),
                Vec3::new(0.07 * C, mid + 0.1 * C, 0.03 * C),
            );
            model.block(plate.0, plate.1, iron);
            let (from, to) = (
                Vec3::new(0.0, mid, 0.03 * C),
                Vec3::new(0.0, mid + 0.16 * C, 0.15 * C),
            );
            model.stick((from, to), C * 0.03, srgb(0.45, 0.3, 0.18));
            model.ball(to, Vec3::splat(C * 0.06), srgb(0.6, 0.12, 0.08));
        }
        SafetyLook::Hole => {
            let stone = srgb(0.62, 0.6, 0.56);
            model.block(
                Vec3::new(-0.1 * C, mid - 0.1 * C, 0.0),
                Vec3::new(0.1 * C, mid + 0.1 * C, 0.025 * C),
                stone,
            );
            let hole = srgb(0.02, 0.02, 0.02);
            model.inlay(
                Vec3::new(-0.03 * C, mid - 0.03 * C, 0.02 * C),
                Vec3::new(0.03 * C, mid + 0.03 * C, 0.03 * C),
                hole,
            );
        }
        SafetyLook::HeatCatch => {
            let copper = srgb(0.72, 0.42, 0.22);
            model.block(
                Vec3::new(-0.08 * C, mid - 0.08 * C, 0.0),
                Vec3::new(0.08 * C, mid + 0.08 * C, 0.05 * C),
                copper,
            );
            let turn = Quat::from_rotation_x(FRAC_PI_2);
            model.cylinder(
                Vec3::new(0.0, mid, 0.07 * C),
                (C * 0.045, C * 0.04),
                turn,
                srgb(0.25, 0.25, 0.25),
            );
        }
        SafetyLook::Lock => {
            let brass = srgb(0.8, 0.62, 0.22);
            let (x, z) = (0.26 * C, 0.26 * C);
            model.block(
                Vec3::new(x - 0.06 * C, 0.0, z - 0.04 * C),
                Vec3::new(x + 0.06 * C, 0.1 * C, z + 0.04 * C),
                brass,
            );
            for dx in [-0.04, 0.04] {
                let (a, b) = (
                    Vec3::new(x + dx * C, 0.1 * C, z),
                    Vec3::new(x + dx * C, 0.16 * C, z),
                );
                model.stick((a, b), C * 0.018, iron);
            }
            model.stick(
                (
                    Vec3::new(x - 0.05 * C, 0.16 * C, z),
                    Vec3::new(x + 0.05 * C, 0.16 * C, z),
                ),
                C * 0.018,
                iron,
            );
        }
    }
}
