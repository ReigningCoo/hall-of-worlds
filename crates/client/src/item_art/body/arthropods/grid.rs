//! A smooth surface told by two numbers a place, from 0 to 1, drawn as a grid.

use bevy::prelude::*;

use super::super::Shaped;

/// `rows` by `columns` of it, facing the way `x` then `y` turn (right-handed).
pub(super) fn grid(point: impl Fn(Vec2) -> Vec3, [rows, columns]: [usize; 2]) -> Shaped {
    const STEP: f32 = 0.01;
    let corner = |row: usize, column: usize| {
        let at = Vec2::new(row as f32 / rows as f32, column as f32 / columns as f32);
        let slope = |way: Vec2| {
            let [low, high] = [at - way * STEP, at + way * STEP];
            point(high.clamp(Vec2::ZERO, Vec2::ONE)) - point(low.clamp(Vec2::ZERO, Vec2::ONE))
        };
        let out = slope(Vec2::X).cross(slope(Vec2::Y)).normalize_or(Vec3::Y);
        (point(at), out)
    };
    let mut surface = Shaped::default();
    for row in 0..rows {
        for column in 0..columns {
            let [a, b, c, d] = [
                corner(row, column),
                corner(row + 1, column),
                corner(row + 1, column + 1),
                corner(row, column + 1),
            ];
            for face in [[a, b, c], [a, c, d]] {
                surface.triangles.push(face.map(|(at, _)| at));
                surface.normals.push(face.map(|(_, out)| out));
            }
        }
    }
    surface
}
