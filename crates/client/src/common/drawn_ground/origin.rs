//! `DrawOrigin`: the cell a level is drawn from.
//!
//! A 32-bit float holds about seven digits. The wilderness's cells are counted
//! across the whole planet (hundreds of thousands of cells, millions of world
//! units), and at that size a model's clothes and outline fight over a few
//! millimetres and blotch. So everything on a level is drawn from an origin
//! cell near the player instead: places are taken from it in whole numbers
//! (or `f64`) first, and only then made `f32`.

use bevy::prelude::*;
use shared::spot::CELL_SPAN;

/// The cell drawn at `(0, 0)`: a place on the level is drawn at its cells
/// from here. Kept in `common::DrawnGround::origin`; `(0, 0)` everywhere but
/// the wilderness.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawOrigin {
    pub x: i64,
    pub y: i64,
}

impl DrawOrigin {
    /// A cell's middle, in cells from the origin (east and south).
    pub fn cell(self, x: i64, y: i64) -> Vec2 {
        Vec2::new((x - self.x) as f32, (y - self.y) as f32)
    }

    /// A place given in cells (`SmoothPosition`, a cell's middle at a whole
    /// number), in cells from the origin.
    pub fn cells(self, x: f64, y: f64) -> Vec2 {
        Vec2::new((x - self.x as f64) as f32, (y - self.y as f64) as f32)
    }

    /// A place given in units (`shared::spot`, 240 a cell), in cells from the
    /// origin.
    pub fn units(self, (x, y): (i64, i64)) -> Vec2 {
        let span = CELL_SPAN;
        let from = |at: i64, origin: i64| (at - origin * span) as f32 / span as f32;
        Vec2::new(from(x, self.x), from(y, self.y))
    }

    /// Back: the cell a place drawn `drawn` cells from the origin is in.
    pub fn cell_of(self, drawn: Vec2) -> (i64, i64) {
        (
            self.x + drawn.x.round() as i64,
            self.y + drawn.y.round() as i64,
        )
    }

    /// Back: a place drawn `drawn` cells from the origin, in units.
    pub fn units_of(self, drawn: Vec2) -> (i64, i64) {
        let span = CELL_SPAN;
        let at = |d: f32, origin: i64| origin * span + (d * span as f32).round() as i64;
        (at(drawn.x, self.x), at(drawn.y, self.y))
    }
}

#[cfg(test)]
mod tests;
