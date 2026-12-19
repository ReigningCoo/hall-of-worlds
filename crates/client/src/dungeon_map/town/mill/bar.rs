//! The pieces sails are made of, drawn faded into one mesh: square bars of
//! wood and flat canvas.

use bevy::prelude::*;

use super::super::super::mesh::Builder;
use super::super::{FENCE_TILE, LIT_WINDOW_TILE, atlas_uv};

/// The canvas's colour over the plain cream of a lit window's pane.
const CANVAS: Vec3 = Vec3::new(0.97, 0.95, 0.9);

/// How a sail's pieces are drawn: in this colour (shade and light), with
/// this much showing at a point.
pub(super) struct Paint<'a> {
    pub(super) colour: Vec3,
    pub(super) fade: &'a dyn Fn(Vec3) -> f32,
}

/// A square bar from `from` to `to`, `side` and `depth` its half widths.
pub(super) struct Bar {
    pub(super) from: Vec3,
    pub(super) to: Vec3,
    pub(super) side: Vec3,
    pub(super) depth: Vec3,
}

impl Bar {
    pub(super) fn draw(&self, builder: &mut Builder, paint: &Paint) {
        for (out, width) in [
            (self.depth, self.side),
            (-self.depth, self.side),
            (self.side, self.depth),
            (-self.side, self.depth),
        ] {
            let corners = [
                self.from + out - width,
                self.to + out - width,
                self.to + out + width,
                self.from + out + width,
            ];
            let uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.2), (0.0, 0.2)]
                .map(|(u, v)| atlas_uv(FENCE_TILE, u, v));
            faded(builder, corners, out, uvs, paint, Vec3::ONE);
        }
    }
}

/// A piece of canvas, seen from both sides (`normal` and away from it).
pub(super) fn canvas(builder: &mut Builder, corners: [Vec3; 4], normal: Vec3, paint: &Paint) {
    // The middle of the pane only, which is all one colour.
    let uvs = [(0.4, 0.4), (0.6, 0.4), (0.6, 0.6), (0.4, 0.6)]
        .map(|(u, v)| atlas_uv(LIT_WINDOW_TILE, u, v));
    faded(builder, corners, normal, uvs, paint, CANVAS);
    faded(builder, corners, -normal, uvs, paint, CANVAS);
}

/// One face, left out when it has faded away entirely.
fn faded(
    builder: &mut Builder,
    corners: [Vec3; 4],
    normal: Vec3,
    uvs: [[f32; 2]; 4],
    paint: &Paint,
    tint: Vec3,
) {
    let fade = corners.map(|c| (paint.fade)(c));
    if fade.iter().all(|&f| f <= 0.0) {
        return;
    }
    let normal = normal.normalize_or_zero();
    let colours = [paint.colour * tint; 4];
    builder.faded(corners, normal, uvs, colours, fade);
}
