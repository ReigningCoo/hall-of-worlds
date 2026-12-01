//! How a mark of mess looks, from its `look` number: crumbs a scatter of
//! small flat flecks in bread and pastry browns, a spill a flat puddle of
//! ale, wine or water with a drop or two beside it. All in cells, about the
//! mark's middle; no outline, as it lies flat.

use bevy::prelude::*;
use shared::inn::{MessKind, MessMark};

use crate::plants::Shell;

/// How thick a fleck or puddle is, in cells.
const THICK: f32 = 0.004;

/// Crumbs' colours (linear): crust, crumb, dark crust.
const CRUMBS: [Vec3; 3] = [
    Vec3::new(0.45, 0.25, 0.08),
    Vec3::new(0.75, 0.6, 0.35),
    Vec3::new(0.25, 0.12, 0.04),
];
/// Spills' colours (linear): ale, wine, water.
const SPILLS: [Vec3; 3] = [
    Vec3::new(0.55, 0.32, 0.05),
    Vec3::new(0.22, 0.02, 0.05),
    Vec3::new(0.45, 0.5, 0.55),
];

/// A run of numbers from the look, each 0 to 1.
struct Rolls(u32);

impl Rolls {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
}

/// The mark as one shell, in cells, its middle at the origin on the ground.
pub(super) fn mess_shell(mark: &MessMark) -> Shell {
    let mut rolls = Rolls(
        u32::from(mark.look)
            .wrapping_mul(2_654_435_761)
            .wrapping_add(7),
    );
    let mut shell = Shell::default();
    match mark.kind {
        MessKind::Crumbs => {
            let flecks = 6 + (rolls.next() * 5.0) as usize;
            for _ in 0..flecks {
                let colour = CRUMBS[(rolls.next() * 3.0) as usize % 3];
                let at = Vec2::new(rolls.next() - 0.5, rolls.next() - 0.5) * 0.6;
                let size = 0.04 + rolls.next() * 0.04;
                fleck(&mut shell, at, Vec2::splat(size), rolls.next(), colour);
            }
        }
        MessKind::Spill => {
            let colour = SPILLS[(rolls.next() * 3.0) as usize % 3];
            let size = Vec2::new(0.18 + rolls.next() * 0.1, 0.12 + rolls.next() * 0.06);
            let at = Vec2::new(rolls.next() - 0.5, rolls.next() - 0.5) * 0.2;
            fleck(&mut shell, at, size, rolls.next(), colour);
            for _ in 0..1 + (rolls.next() * 2.0) as usize {
                let drop = at + Vec2::new(rolls.next() - 0.5, rolls.next() - 0.5) * 0.5;
                fleck(&mut shell, drop, Vec2::splat(0.03), 0.0, colour);
            }
        }
    }
    shell
}

/// A flat oval `size` across (half widths), turned by `turn` of a circle.
fn fleck(shell: &mut Shell, at: Vec2, size: Vec2, turn: f32, colour: Vec3) {
    let mesh = Cylinder::new(1.0, 1.0).mesh().resolution(10).build();
    let place = Transform::from_xyz(at.x, THICK / 2.0, at.y)
        .with_rotation(Quat::from_rotation_y(turn * std::f32::consts::TAU))
        .with_scale(Vec3::new(size.x, THICK, size.y));
    shell.add(&mesh, place, colour);
}

#[cfg(test)]
mod tests;
