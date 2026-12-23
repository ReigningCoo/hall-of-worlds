//! The target ring's measures for a creature of any size, as its shader
//! draws them (`ring_material`).

use bevy::prelude::*;

/// The line's width as a share of the ring's radius, and the least and most
/// it is, in 3D units: seen round something tiny, not heavy round a giant.
const LINE: f32 = 0.14;
const LEAST_LINE: f32 = 0.45;
const MOST_LINE: f32 = 1.5;
/// How far in from the line the ticks reach, as a share of the radius.
const TICK: f32 = 0.24;
/// The white edge's width all round the black, as a share of the line's.
const EDGE: f32 = 0.35;

/// A ring's measures, in 3D units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ring {
    /// Out to the black line's outer side.
    outer: f32,
    line: f32,
    /// In to where the ticks end.
    tick_end: f32,
    edge: f32,
}

impl Ring {
    /// Round a creature whose circle is `radius`: its white edge ends there.
    pub fn round(radius: f32) -> Self {
        let line = (radius * LINE).clamp(LEAST_LINE, MOST_LINE);
        let edge = line * EDGE;
        let outer = radius - edge;
        Self {
            outer,
            line,
            tick_end: outer - line - radius * TICK,
            edge,
        }
    }

    /// As the shader takes it.
    pub fn uniform(self) -> Vec4 {
        Vec4::new(self.outer, self.line, self.tick_end, self.edge)
    }
}

#[cfg(test)]
mod tests;
