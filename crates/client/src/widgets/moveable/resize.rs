//! Resizing a moving panel by any of its four corners (`<panel resizable>`):
//! the grips, the sums, and the message saying its size once let go.

use bevy::prelude::*;

use super::super::SHADED_EDGE;
use super::{MoveablePanel, PanelPart};

/// The least a resizable panel may be, in logical pixels.
pub const LEAST_PANEL_SIZE: Vec2 = Vec2::new(200.0, 120.0);
/// A corner grip's square, which also takes fingers' presses.
const GRIP: f32 = 16.0;
/// Its two lines: how long, how thick, and how far in from the panel's edge.
const LINE: f32 = 9.0;
const THICKNESS: f32 = 2.0;
const INSET: f32 = 3.0;

/// One of a panel's corners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub const ALL: [Corner; 4] = [
        Corner::TopLeft,
        Corner::TopRight,
        Corner::BottomLeft,
        Corner::BottomRight,
    ];

    fn left(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::BottomLeft)
    }

    fn top(self) -> bool {
        matches!(self, Corner::TopLeft | Corner::TopRight)
    }
}

/// A resizable panel was resized by a corner and let go: its size now, in
/// logical pixels. Where it is now comes as `PanelMoved` with it.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct PanelResized {
    pub panel: Entity,
    pub size: Vec2,
}

/// A corner being dragged: which, of what, where the panel was and how big
/// when it started, and how far it has been dragged since. Worked out from
/// the start each time, so a corner held against a limit and brought back
/// meets the panel where it was.
pub(super) struct Resizing {
    panel: Entity,
    corner: Corner,
    start: (Vec2, Vec2),
    by: Vec2,
}

impl Resizing {
    /// Starts dragging a corner of a panel, if it is resizable.
    pub(super) fn start(panel: Entity, corner: Corner, moveable: &MoveablePanel) -> Option<Self> {
        let size = moveable.size?;
        Some(Self {
            panel,
            corner,
            start: (moveable.at, size),
            by: Vec2::ZERO,
        })
    }

    /// Let go: `place_panels` says where it is and how big.
    pub(super) fn finish(self, panels: &mut Query<(&mut MoveablePanel, &mut GlobalZIndex)>) {
        if let Ok((mut moveable, _)) = panels.get_mut(self.panel) {
            moveable.dropped = true;
            moveable.resized = true;
        }
    }
}

/// Drags the corner `by` further, inside `window` (nothing known: no limit).
pub(super) fn resize_by(
    resizing: &mut Resizing,
    by: Vec2,
    window: Vec2,
    panels: &mut Query<(&mut MoveablePanel, &mut GlobalZIndex)>,
) {
    resizing.by += by;
    let window = if window == Vec2::ZERO {
        Vec2::INFINITY
    } else {
        window
    };
    let Ok((mut moveable, _)) = panels.get_mut(resizing.panel) else {
        return;
    };
    let least = LEAST_PANEL_SIZE.min(window);
    let (at, size) = resized(resizing.start, resizing.corner, resizing.by, least, window);
    moveable.at = at;
    moveable.size = Some(size);
}

/// A panel's place and size after dragging `corner` by `by` from where it
/// started (`at`, `size`): the opposite corner stays put, it is never less
/// than `least`, and the dragged edges never leave the window.
pub(super) fn resized(
    (at, size): (Vec2, Vec2),
    corner: Corner,
    by: Vec2,
    least: Vec2,
    window: Vec2,
) -> (Vec2, Vec2) {
    let (mut low, mut high) = (at, at + size);
    if corner.left() {
        low.x = (low.x + by.x).min(high.x - least.x).max(0.0);
    } else {
        high.x = (high.x + by.x)
            .max(low.x + least.x)
            .min(window.x.max(low.x + least.x));
    }
    if corner.top() {
        low.y = (low.y + by.y).min(high.y - least.y).max(0.0);
    } else {
        high.y = (high.y + by.y)
            .max(low.y + least.y)
            .min(window.y.max(low.y + least.y));
    }
    (low, high - low)
}

/// The four corner grips of a resizable panel: two short lines in each
/// corner, in front of the rest of the panel.
pub(super) fn spawn_corners(commands: &mut Commands, panel: Entity) {
    for corner in Corner::ALL {
        let (left, top) = (corner.left(), corner.top());
        let side = |near: bool| if near { px(0.0) } else { Val::Auto };
        let grip = commands
            .spawn((
                PanelPart::Corner(panel, corner),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(GRIP),
                    height: px(GRIP),
                    left: side(left),
                    right: side(!left),
                    top: side(top),
                    bottom: side(!top),
                    ..default()
                },
                ZIndex(1),
                ChildOf(panel),
            ))
            .id();
        // Along the edge across, and down the edge at the side, a little in.
        let inset = |near: bool| if near { px(INSET) } else { Val::Auto };
        let line = |width: f32, height: f32| {
            (
                Node {
                    position_type: PositionType::Absolute,
                    width: px(width),
                    height: px(height),
                    left: inset(left),
                    right: inset(!left),
                    top: inset(top),
                    bottom: inset(!top),
                    ..default()
                },
                BackgroundColor(SHADED_EDGE),
                ChildOf(grip),
            )
        };
        commands.spawn(line(LINE, THICKNESS));
        commands.spawn(line(THICKNESS, LINE));
    }
}
