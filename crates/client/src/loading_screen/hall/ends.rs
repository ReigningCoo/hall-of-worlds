//! The picture's two ends fading into the stars, on windows wider than it gets.

use bevy::prelude::*;
use bevy::ui::{BackgroundGradient, ColorStop, LinearGradient};

use super::place::HallPlace;

/// How much of the picture's width each end fades over.
const FADES_OVER: f32 = 0.07;

/// Black over one end of the picture, thinning towards its middle.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum End {
    Left,
    Right,
}

pub(super) fn end(end: End) -> impl Bundle {
    // Light adds up faster than it looks to, so an even thinning would show
    // the picture's edge: the black stays thick for longer.
    let stop = |alpha, at| ColorStop::percent(Color::BLACK.with_alpha(alpha), at);
    let stops = vec![
        stop(1.0, 0.0),
        stop(0.99, 15.0),
        stop(0.93, 35.0),
        stop(0.75, 60.0),
        stop(0.0, 100.0),
    ];
    let fading = match end {
        End::Left => LinearGradient::to_right(stops),
        End::Right => LinearGradient::to_left(stops),
    };
    (end, BackgroundGradient::from(fading))
}

impl End {
    /// Puts it over its end of the picture, or away where the picture fills
    /// the window. A pixel over the edge, so no line of it is left.
    pub(super) fn fit(self, place: &HallPlace, node: &mut Node) {
        node.display = match place.fades {
            true => Display::Flex,
            false => Display::None,
        };
        let width = place.size.x * FADES_OVER;
        let left = match self {
            Self::Left => place.left - 1.0,
            Self::Right => place.left + place.size.x - width,
        };
        (node.left, node.top) = (px(left), px(0));
        (node.width, node.height) = (px(width + 1.0), px(place.size.y));
    }
}
