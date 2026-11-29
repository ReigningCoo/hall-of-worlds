//! A marker's sign as a flat mesh: its "!" or "?" in its colour over a black
//! copy grown all round, its ring (black outlines, owner). One unit tall, its
//! foot on the origin, flat in X and Y and facing +Z, so it faces the camera
//! when turned as the camera is. The ring's triangles come first: drawn with no
//! depth test (`on_top`), a mesh's triangles are drawn in order, so the sign
//! covers its ring.

use std::f32::consts::PI;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::MarkLook;

/// How far the black ring reaches round the sign, in sign heights.
const RING: f32 = 0.07;
/// The dot under either sign: its middle's height and its radius.
const DOT_AT: f32 = 0.12;
const DOT: f32 = 0.12;
/// The "!"'s bar: from this height to the top, this wide at the top and foot.
const BAR_FOOT: f32 = 0.34;
const BAR_TOP_WIDTH: f32 = 0.34;
const BAR_FOOT_WIDTH: f32 = 0.2;
/// The "?"'s hook: an arc round this height, of this radius (to the middle of
/// its stroke) and stroke, from a little under its left round the top to its
/// bottom; then a stem down to `STEM_FOOT`.
const HOOK_AT: f32 = 0.72;
const HOOK: f32 = 0.2;
const STROKE: f32 = 0.16;
const HOOK_FROM: f32 = PI * 0.9;
const HOOK_TO: f32 = -PI * 0.5;
const STEM_FOOT: f32 = 0.38;
/// Pieces round a circle.
const SEGMENTS: u32 = 24;

/// The mesh for a marker that looks like `look`.
pub(super) fn sign_mesh(look: MarkLook) -> Mesh {
    let mut shape = Shape::default();
    let black = LinearRgba::BLACK.to_f32_array();
    let colour = look.colour().to_linear().to_f32_array();
    for (grow, colour) in [(RING, black), (0.0, colour)] {
        shape.colour = colour;
        shape.disc(Vec2::new(0.0, DOT_AT), DOT + grow);
        match look.ready {
            false => shape.bar(grow),
            true => shape.hook(grow),
        }
    }
    shape.into_mesh()
}

/// Triangles in one colour at a time.
#[derive(Default)]
struct Shape {
    positions: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
    colour: [f32; 4],
}

impl Shape {
    /// A four-cornered piece, its corners in order round it.
    fn quad(&mut self, corners: [Vec2; 4]) {
        let start = self.positions.len() as u32;
        (self.positions).extend(corners.map(|c| [c.x, c.y, 0.0]));
        self.colours.extend([self.colour; 4]);
        (self.indices).extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }

    fn disc(&mut self, middle: Vec2, radius: f32) {
        self.arc(middle, (0.0, radius), (0.0, 2.0 * PI));
    }

    /// A ring's piece round `middle` between radii `(inner, outer)`, from one
    /// angle to the other.
    fn arc(&mut self, middle: Vec2, (inner, outer): (f32, f32), (from, to): (f32, f32)) {
        let steps = ((to - from).abs() / (2.0 * PI) * SEGMENTS as f32)
            .ceil()
            .max(1.0) as u32;
        let at = |step: u32| Vec2::from_angle(from + (to - from) * step as f32 / steps as f32);
        for step in 0..steps {
            let (a, b) = (at(step), at(step + 1));
            let corners = [a * inner, a * outer, b * outer, b * inner];
            self.quad(corners.map(|corner| middle + corner));
        }
    }

    /// The "!"'s bar, grown by `grow` all round.
    fn bar(&mut self, grow: f32) {
        let (top, foot) = (1.0 + grow, BAR_FOOT - grow);
        let (top_half, foot_half) = (BAR_TOP_WIDTH / 2.0 + grow, BAR_FOOT_WIDTH / 2.0 + grow);
        self.quad([
            Vec2::new(-foot_half, foot),
            Vec2::new(foot_half, foot),
            Vec2::new(top_half, top),
            Vec2::new(-top_half, top),
        ]);
    }

    /// The "?"'s hook and stem, grown by `grow` all round.
    fn hook(&mut self, grow: f32) {
        let middle = Vec2::new(0.0, HOOK_AT);
        let half = STROKE / 2.0 + grow;
        // The ends grown by as much along the arc.
        let past = grow / HOOK;
        let radii = (HOOK - half, HOOK + half);
        self.arc(middle, radii, (HOOK_FROM + past, HOOK_TO));
        let (top, foot) = (HOOK_AT - HOOK, STEM_FOOT - grow);
        self.quad([
            Vec2::new(-half, foot),
            Vec2::new(half, foot),
            Vec2::new(half, top),
            Vec2::new(-half, top),
        ]);
    }

    fn into_mesh(self) -> Mesh {
        let normals = vec![[0.0, 0.0, 1.0]; self.positions.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}
