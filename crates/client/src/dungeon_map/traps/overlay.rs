//! A known hidden trap's flat red overlay on its cell: a red square, and on
//! it a darker sign by kind once identified (rings for a snare, teeth for
//! jaws, a grid for a net...), and a brass pip along its near edge for each
//! part of a puzzle safety known (trap puzzles plan PR 4). Flat boxes with
//! no outline, just over the ground.

use bevy::prelude::*;
use shared::trap::{Device, TrapPiece, TriggerItem};

use super::super::CELL_SIZE;
use super::super::decor::{Model, srgb};
use super::look::red;

const C: f32 = CELL_SIZE;
/// How high the square's top stands over the ground.
const LIFT: f32 = C * 0.015;
/// How high a sign's top stands over the square's.
const SIGN: f32 = C * 0.006;
/// Half the square's width.
const HALF: f32 = C * 0.42;

pub(super) fn build(model: &mut Model, piece: Option<TrapPiece>, parts: u8) {
    model.inlay(
        Vec3::new(-HALF, LIFT - C * 0.01, -HALF),
        Vec3::new(HALF, LIFT, HALF),
        red(),
    );
    pips(model, parts);
    let Some(piece) = piece else {
        return;
    };
    let mut sign = Sign(model, srgb(0.4, 0.02, 0.02));
    match piece {
        TrapPiece::Device(device) => device_sign(&mut sign, device),
        TrapPiece::Trigger(TriggerItem::Tripwire) => {
            sign.1 = srgb(0.95, 0.85, 0.7);
            sign.bar((-HALF, -0.01 * C), (HALF, 0.01 * C));
        }
        TrapPiece::Trigger(TriggerItem::PressurePlate) => sign.frame(0.26 * C, 0.05 * C),
    }
}

/// A brass pip for each part, in a row along the square's south edge.
fn pips(model: &mut Model, parts: u8) {
    let mut sign = Sign(model, srgb(0.85, 0.66, 0.24));
    let gap = 0.12 * C;
    let first = -(f32::from(parts.saturating_sub(1))) * gap / 2.0;
    for i in 0..parts {
        let x = first + f32::from(i) * gap;
        sign.dot((x, HALF - 0.07 * C), 0.035 * C);
    }
}

/// The sign for a device.
fn device_sign(sign: &mut Sign, device: Device) {
    let c = C;
    match device {
        Device::Snare => {
            sign.frame(0.22 * c, 0.05 * c);
            sign.dot((0.0, 0.0), 0.05 * c);
        }
        Device::JawTrap => {
            for i in -2..=2 {
                let x = i as f32 * 0.1 * c;
                sign.dot((x, -0.08 * c), 0.035 * c);
                sign.dot((x + 0.05 * c, 0.08 * c), 0.035 * c);
            }
        }
        Device::Pit { spikes } => {
            sign.bar((-0.28 * c, -0.28 * c), (0.28 * c, 0.28 * c));
            if spikes {
                sign.1 = srgb(0.75, 0.75, 0.75);
                for (x, z) in [(-0.12, -0.12), (0.12, -0.12), (-0.12, 0.12), (0.12, 0.12)] {
                    sign.dot((x * c, z * c), 0.04 * c);
                }
            }
        }
        Device::Spikes => {
            for i in -1..=1 {
                for j in -1..=1 {
                    sign.dot((i as f32 * 0.2 * c, j as f32 * 0.2 * c), 0.045 * c);
                }
            }
        }
        Device::Caltrops => {
            for (x, z) in [
                (-0.2, -0.15),
                (0.15, -0.22),
                (0.0, 0.05),
                (-0.18, 0.22),
                (0.24, 0.18),
            ] {
                sign.dot((x * c, z * c), 0.04 * c);
            }
        }
        Device::ArrowTrap => {
            sign.bar((-0.3 * c, -0.025 * c), (0.18 * c, 0.025 * c));
            sign.bar((0.18 * c, -0.09 * c), (0.3 * c, 0.09 * c));
        }
        Device::Flaming(_) => {
            sign.1 = srgb(1.0, 0.55, 0.1);
            sign.bar((-0.22 * c, -0.22 * c), (0.22 * c, 0.22 * c));
        }
        Device::Net => {
            for k in [-0.15, 0.0, 0.15] {
                sign.bar((-0.3 * c, (k - 0.015) * c), (0.3 * c, (k + 0.015) * c));
                sign.bar(((k - 0.015) * c, -0.3 * c), ((k + 0.015) * c, 0.3 * c));
            }
        }
        Device::Deadfall => sign.bar((-0.32 * c, -0.09 * c), (0.32 * c, 0.09 * c)),
        Device::Trapdoor => {
            sign.frame(0.3 * c, 0.04 * c);
            sign.bar((-0.3 * c, 0.2 * c), (0.3 * c, 0.3 * c));
        }
        Device::Gas => {
            sign.1 = srgb(0.45, 0.75, 0.2);
            for (x, z) in [(-0.14, 0.08), (0.12, 0.1), (0.0, -0.14)] {
                sign.dot((x * c, z * c), 0.08 * c);
            }
        }
        Device::Alarm => {
            sign.bar((-0.2 * c, -0.2 * c), (0.2 * c, -0.1 * c));
            sign.bar((-0.04 * c, -0.1 * c), (0.04 * c, 0.24 * c));
        }
        Device::Needle => sign.bar((-0.3 * c, -0.012 * c), (0.3 * c, 0.012 * c)),
    }
}

/// Signs drawn on the square, in a colour.
struct Sign<'a>(&'a mut Model, Vec3);

impl Sign<'_> {
    /// A flat box from corner `(x, z)` to corner `(x, z)`.
    fn bar(&mut self, (x0, z0): (f32, f32), (x1, z1): (f32, f32)) {
        let low = Vec3::new(x0, LIFT, z0);
        self.0.inlay(low, Vec3::new(x1, LIFT + SIGN, z1), self.1);
    }

    /// A square dot `half` across each way from its middle.
    fn dot(&mut self, (x, z): (f32, f32), half: f32) {
        self.bar((x - half, z - half), (x + half, z + half));
    }

    /// A square ring `half` out to its outer edge, `width` wide.
    fn frame(&mut self, half: f32, width: f32) {
        let inner = half - width;
        self.bar((-half, -half), (half, -inner));
        self.bar((-half, inner), (half, half));
        self.bar((-half, -inner), (-inner, inner));
        self.bar((inner, -inner), (half, inner));
    }
}
