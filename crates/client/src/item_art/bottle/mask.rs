//! Where a bottle's liquid is in its picture: its body's triangles put where the
//! picture's camera sees them and filled into a small grid of how much of each
//! pixel they cover, for the moving liquid drawn over the picture (`motion.rs`).

use bevy::prelude::*;

use super::super::VIEW_WIDTH;
use super::liquid_body::band;
use super::look::Shape;
use super::picture_axes;

/// Each pixel is tried at this many points across and down.
const SAMPLES: usize = 4;

/// How much of each of `pixels` × `pixels` the liquid covers (0 to 255, rows
/// from the top), and the share of the picture it reaches across (`min.x` to
/// `max.x`) and down, or none if it covers nothing.
pub(super) fn liquid_mask(shape: Shape, fitted: Transform, pixels: usize) -> (Vec<u8>, Rect) {
    let fine = pixels * SAMPLES;
    let (positions, _, indices) = band(shape, 0.0, 1.0).triangles();
    let (right, up) = picture_axes();
    // A point's place in the picture, in fine samples from its top left.
    let place = |point: Vec3| {
        let at = fitted.transform_point(point);
        let share = Vec2::new(
            at.dot(right) / VIEW_WIDTH + 0.5,
            0.5 - at.dot(up) / VIEW_WIDTH,
        );
        share * fine as f32
    };
    let placed: Vec<Vec2> = positions.into_iter().map(place).collect();
    let mut covered = vec![false; fine * fine];
    for triangle in indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| placed[i as usize]);
        fill(&mut covered, fine, a, b, c);
    }
    let mut mask = vec![0u8; pixels * pixels];
    // Grown from nothing (`Rect::new` would put its corners in order).
    let mut area = Rect {
        min: Vec2::ONE,
        max: Vec2::ZERO,
    };
    for y in 0..pixels {
        for x in 0..pixels {
            let mut count = 0;
            for row in 0..SAMPLES {
                let start = (y * SAMPLES + row) * fine + x * SAMPLES;
                count += covered[start..start + SAMPLES]
                    .iter()
                    .filter(|&&c| c)
                    .count();
            }
            if count == 0 {
                continue;
            }
            mask[y * pixels + x] = (count * 255 / (SAMPLES * SAMPLES)) as u8;
            let size = pixels as f32;
            area.min = area.min.min(Vec2::new(x as f32, y as f32) / size);
            area.max = area
                .max
                .max(Vec2::new(x as f32 + 1.0, y as f32 + 1.0) / size);
        }
    }
    (mask, area)
}

/// Marks the samples whose middles are inside the triangle, whichever way round it is.
fn fill(covered: &mut [bool], fine: usize, a: Vec2, b: Vec2, c: Vec2) {
    let twice_area = (b - a).perp_dot(c - a);
    if twice_area.abs() < 1e-6 {
        return;
    }
    let low = a.min(b).min(c).floor().max(Vec2::ZERO);
    let high = a.max(b).max(c).ceil().min(Vec2::splat(fine as f32));
    for y in low.y as usize..high.y as usize {
        for x in low.x as usize..high.x as usize {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let sides = [
                (b - a).perp_dot(p - a),
                (c - b).perp_dot(p - b),
                (a - c).perp_dot(p - c),
            ];
            if sides.iter().all(|&s| s * twice_area >= 0.0) {
                covered[y * fine + x] = true;
            }
        }
    }
}
