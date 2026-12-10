//! What drawing the land needs: whether the level is the wilderness, and the
//! ground's shape. Its ground's textures are `outdoor_ground`'s.

use crate::common::DrawnGround;

/// The land, for drawing.
#[derive(Clone, Copy)]
pub struct Wild<'a> {
    /// Whether the level is the wilderness (its grass, trees and World Gates
    /// stand on the land's own ground).
    pub wilderness: bool,
    pub heights: &'a DrawnGround,
}
