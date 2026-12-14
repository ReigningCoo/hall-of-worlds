//! Traps that can be seen drawn as themselves (the plan: only what a
//! set-off trap leaves in view, and what is never hidden): an open pit,
//! sprung spikes, caltrops, a sprung snare or jaws, a fallen net or
//! deadfall, an open trapdoor, spilt oil, a hanging bell, a stretched
//! tripwire, a plate. Simple coloured solids with black outlines.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use shared::trap::{Device, TrapPiece, TriggerItem};

use super::super::CELL_SIZE;
use super::super::decor::{Model, srgb};

const C: f32 = CELL_SIZE;

pub(super) fn build(model: &mut Model, piece: TrapPiece) {
    let (wood, rope, steel) = (
        srgb(0.45, 0.3, 0.18),
        srgb(0.72, 0.62, 0.42),
        srgb(0.62, 0.64, 0.68),
    );
    let dark = srgb(0.05, 0.04, 0.03);
    let flat = C * 0.01;
    match piece {
        TrapPiece::Device(Device::Pit { spikes }) => {
            model.oval(Vec3::Y * flat, Vec3::new(C * 0.8, flat, C * 0.8), dark);
            model.hoop(Vec3::Y * flat, (C * 0.42, C * 0.06), srgb(0.36, 0.26, 0.16));
            if spikes {
                for (x, z) in [(-0.15, -0.1), (0.12, -0.16), (0.0, 0.12), (0.2, 0.1)] {
                    let at = Vec3::new(x * C, C * 0.05, z * C);
                    model.cone(at, (C * 0.03, C * 0.1), steel);
                }
            }
        }
        TrapPiece::Device(Device::Spikes) => {
            model.block(
                Vec3::new(-0.3, 0.0, -0.3) * C,
                Vec3::new(0.3, 0.03, 0.3) * C,
                wood,
            );
            for i in -1..=1 {
                for j in -1..=1 {
                    let at = Vec3::new(i as f32 * 0.18, 0.09, j as f32 * 0.18) * C;
                    model.cone(at, (C * 0.035, C * 0.12), steel);
                }
            }
        }
        TrapPiece::Device(Device::Caltrops) => {
            for (x, z) in [
                (-0.2, -0.15),
                (0.15, -0.22),
                (0.0, 0.05),
                (-0.18, 0.22),
                (0.24, 0.18),
            ] {
                let at = Vec3::new(x * C, C * 0.03, z * C);
                model.cone(at, (C * 0.03, C * 0.06), steel);
            }
        }
        TrapPiece::Device(Device::Snare) => {
            model.hoop(Vec3::Y * C * 0.02, (C * 0.2, C * 0.025), rope);
            model.stick(
                (Vec3::new(0.2, 0.0, 0.0) * C, Vec3::new(0.3, 0.2, 0.0) * C),
                C * 0.04,
                wood,
            );
        }
        TrapPiece::Device(Device::JawTrap) => {
            model.hoop(Vec3::Y * C * 0.02, (C * 0.18, C * 0.035), steel);
            for i in 0..8 {
                let turn = i as f32 * FRAC_PI_2 / 2.0;
                let at = Vec3::new(turn.cos() * 0.13, 0.05, turn.sin() * 0.13) * C;
                model.cone(at, (C * 0.025, C * 0.06), steel);
            }
        }
        TrapPiece::Device(Device::Net) => {
            for k in [-0.3, -0.15, 0.0, 0.15, 0.3] {
                let (a, b) = (Vec3::new(-0.38, 0.02, k), Vec3::new(0.38, 0.02, k));
                model.stick((a * C, b * C), C * 0.015, rope);
                let (a, b) = (Vec3::new(k, 0.025, -0.38), Vec3::new(k, 0.025, 0.38));
                model.stick((a * C, b * C), C * 0.015, rope);
            }
        }
        TrapPiece::Device(Device::Deadfall) => {
            let turn = Quat::from_rotation_z(FRAC_PI_2);
            model.cylinder(Vec3::Y * C * 0.1, (C * 0.1, C * 0.8), turn, wood);
            let stone = srgb(0.5, 0.5, 0.48);
            model.ball(Vec3::new(0.2, 0.06, 0.25) * C, Vec3::splat(C * 0.12), stone);
            model.ball(
                Vec3::new(-0.25, 0.05, -0.2) * C,
                Vec3::splat(C * 0.1),
                stone,
            );
        }
        TrapPiece::Device(Device::Trapdoor) => {
            model.block(
                Vec3::new(-0.35, 0.0, -0.35) * C,
                Vec3::new(0.35, 0.01, 0.35) * C,
                dark,
            );
            let lid = Quat::from_rotation_x(-1.2);
            let at = Vec3::new(0.0, 0.33, -0.36) * C;
            model.cuboid(at, Vec3::new(0.7, 0.7, 0.04) * C, lid, wood);
        }
        TrapPiece::Device(Device::Flaming(_)) => {
            model.oval(
                Vec3::Y * flat,
                Vec3::new(C * 0.7, flat, C * 0.55),
                srgb(0.12, 0.1, 0.05),
            );
        }
        TrapPiece::Device(Device::Alarm) => {
            model.stick((Vec3::ZERO, Vec3::new(0.0, 0.6, 0.0) * C), C * 0.04, wood);
            model.cone(
                Vec3::new(0.0, 0.5, 0.0) * C,
                (C * 0.08, C * 0.12),
                srgb(0.8, 0.62, 0.2),
            );
        }
        TrapPiece::Device(Device::Gas) => {
            model.ball(
                Vec3::Y * C * 0.05,
                Vec3::new(0.2, 0.1, 0.2) * C,
                srgb(0.4, 0.55, 0.25),
            );
        }
        TrapPiece::Device(Device::ArrowTrap | Device::Needle) => {
            // In a wall or a lock: seen only as a small dark slot.
            model.block(
                Vec3::new(-0.05, 0.0, -0.05) * C,
                Vec3::new(0.05, 0.02, 0.05) * C,
                dark,
            );
        }
        TrapPiece::Trigger(TriggerItem::Tripwire) => {
            for x in [-0.42, 0.42] {
                model.stick(
                    (Vec3::new(x, 0.0, 0.0) * C, Vec3::new(x, 0.12, 0.0) * C),
                    C * 0.03,
                    wood,
                );
            }
            let (a, b) = (Vec3::new(-0.42, 0.08, 0.0), Vec3::new(0.42, 0.08, 0.0));
            model.stick((a * C, b * C), C * 0.008, rope);
        }
        TrapPiece::Trigger(TriggerItem::PressurePlate) => {
            let stone = srgb(0.55, 0.53, 0.5);
            model.block(
                Vec3::new(-0.28, 0.0, -0.28) * C,
                Vec3::new(0.28, 0.025, 0.28) * C,
                stone,
            );
        }
    }
}
