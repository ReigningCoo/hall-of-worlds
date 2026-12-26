//! Where the Hall's picture goes in the window (owner): pinned to the top and
//! as wide as the window, so wider windows show less of the floor. Squarer
//! windows than the picture cut both its sides alike, and very wide ones have
//! stars either side of it.

use bevy::math::Vec2;

/// The picture's width by its height.
const SHAPE: f32 = 4.0 / 3.0;
/// The widest it gets, in the window's heights: any wider and the tops of the
/// gates are all there is of it.
const WIDEST: f32 = 3.0;

/// Where the picture goes, in the units the window was given in. Its top is
/// the window's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct HallPlace {
    pub left: f32,
    pub size: Vec2,
    /// The window goes on past its ends, which fade into the stars.
    pub fades: bool,
}

impl HallPlace {
    pub fn in_window(window: Vec2) -> Self {
        let width = window.x.min(window.y * WIDEST).max(window.y * SHAPE);
        Self {
            left: (window.x - width) / 2.0,
            size: Vec2::new(width, width / SHAPE),
            fades: width < window.x,
        }
    }
}

#[cfg(test)]
mod tests;
