//! Wood's end, its growth rings round a heart off the tile, drawn here from
//! seeded noise (Poly Haven has no end grain): grey, tiling both ways, with a
//! flat normal map. Furniture tints it by its wood, as it does the grains.

use image::{Rgb, RgbImage};
use std::f32::consts::TAU;

/// The rings' picture and a flat normal map, `size` pixels square.
pub fn draw(size: u32) -> (RgbImage, RgbImage) {
    let lattice = Lattice::new(4, 0x0e9d_67a1);
    let colour = RgbImage::from_fn(size, size, |x, y| {
        let (u, v) = (
            (x as f32 + 0.5) / size as f32,
            (y as f32 + 0.5) / size as f32,
        );
        let distance = (u + 0.4).hypot(v - 1.3);
        let wobble = (lattice.at(u, v) - 0.5) * 0.05;
        let ring = 0.5 + 0.5 * (TAU * (distance + wobble) * 12.0).sin();
        let shade = (0.75 - 0.3 * ring.powi(3)).clamp(0.0, 1.0);
        let grey = (120.0 + shade * 135.0) as u8;
        Rgb([grey; 3])
    });
    let normal = RgbImage::from_pixel(size, size, Rgb([128, 128, 255]));
    (colour, normal)
}

/// Smooth value noise on a wrapping lattice: `u` and `v` from 0 to 1 repeat.
struct Lattice {
    period: usize,
    values: Vec<f32>,
}

impl Lattice {
    fn new(period: usize, seed: u64) -> Self {
        let mut state = seed;
        let values = (0..period * period)
            .map(|_| {
                // A small linear congruential generator: only its look matters.
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                (state >> 40) as f32 / (1u64 << 24) as f32
            })
            .collect();
        Self { period, values }
    }

    fn at(&self, u: f32, v: f32) -> f32 {
        let period = self.period as f32;
        let (gu, gv) = (u * period, v * period);
        let (u0, v0) = (gu.floor(), gv.floor());
        let (fu, fv) = (gu - u0, gv - v0);
        let (su, sv) = (fu * fu * (3.0 - 2.0 * fu), fv * fv * (3.0 - 2.0 * fv));
        let value = |i: f32, j: f32| {
            let wrap = |n: f32| (n as i64).rem_euclid(self.period as i64) as usize;
            self.values[wrap(j) * self.period + wrap(i)]
        };
        let top = value(u0, v0) * (1.0 - su) + value(u0 + 1.0, v0) * su;
        let bottom = value(u0, v0 + 1.0) * (1.0 - su) + value(u0 + 1.0, v0 + 1.0) * su;
        top * (1.0 - sv) + bottom * sv
    }
}
