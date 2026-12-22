//! `SafeArea`: how far in from each edge of the window the interface keeps,
//! clear of a notch, a camera hole, rounded corners and bars.

use bevy::prelude::*;

/// How far in from each edge the interface keeps, in physical pixels: none on
/// desktops and in browsers; on phones and tablets what the system says
/// (Android's display cutout and any bars showing; iOS's safe area).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeArea {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl SafeArea {
    /// The same in the interface's own pixels (`Val::Px`), at this window
    /// scale and interface size (`UiScale`).
    pub fn in_ui_pixels(self, scale_factor: f32, ui_scale: f32) -> Self {
        let per = (scale_factor * ui_scale).max(f32::EPSILON);
        Self {
            left: self.left / per,
            top: self.top / per,
            right: self.right / per,
            bottom: self.bottom / per,
        }
    }

    /// The same, clear of an iPad's curved corners at the top too. iOS leaves
    /// room for the home bar at the bottom and says nothing of the corners,
    /// but only screens with a home bar have curved ones: so the top is kept
    /// at least as far in as the bottom. An iPhone held sideways has insets
    /// at its sides, which clear its corners already.
    #[cfg_attr(not(target_os = "ios"), allow(dead_code))]
    pub(super) fn clear_of_corners(self) -> Self {
        if self.left > 0.0 || self.right > 0.0 {
            return self;
        }
        Self {
            top: self.top.max(self.bottom),
            ..self
        }
    }
}

/// Where a document standing on its own over the game (`dom::top_strip`,
/// `bottom_strip`) goes, kept in from the edges: each of its sides given in
/// pixels (left, top, right, bottom) moves in by that side's inset (in the
/// interface's pixels); a side not given, or given in `%`, stays.
#[cfg_attr(not(mobile), allow(dead_code))]
pub(super) fn pushed_in(sides: [Val; 4], area: SafeArea) -> [Val; 4] {
    let insets = [area.left, area.top, area.right, area.bottom];
    let mut pushed = sides;
    for (side, inset) in pushed.iter_mut().zip(insets) {
        if let Val::Px(at) = side {
            *at += inset;
        }
    }
    pushed
}

#[cfg(test)]
mod tests;
