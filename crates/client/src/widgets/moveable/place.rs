//! Keeping panels on screen, also when the window changes.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::{Dragging, MoveablePanel, PanelMoved, PanelPlace, PanelResized};
use crate::common::interface_area;
use crate::phone::SafeArea;

/// Where a panel of this size goes, wanted at `at`: wholly on the screen if it
/// fits, otherwise with the top of it on the screen, for the title bar. One too
/// wide moves across as far as its far edge, so its close button can always be
/// reached.
pub(super) fn on_screen(at: Vec2, size: Vec2, window: Vec2) -> Vec2 {
    let room = window - size;
    Vec2::new(
        at.x.clamp(room.x.min(0.0), room.x.max(0.0)),
        at.y.min(room.y).max(0.0),
    )
}

/// Where a panel of this size first goes in the window: a place given from
/// an edge is that far in from the safe area's edge (phones and tablets: the
/// notch, rounded corners and home bar; none elsewhere), as the HUD's own
/// buttons are, so a panel above them stays above them.
pub(super) fn first_place(first: PanelPlace, size: Vec2, window: Vec2, inset: SafeArea) -> Vec2 {
    let top_left = Vec2::new(inset.left, inset.top);
    let bottom_right = Vec2::new(inset.right, inset.bottom);
    match first {
        PanelPlace::TopLeft(at) => at + top_left,
        PanelPlace::BottomRight(gap) => window - size - gap - bottom_right,
        PanelPlace::BottomLeft(gap) => {
            Vec2::new(gap.x + inset.left, window.y - size.y - gap.y - inset.bottom)
        }
        PanelPlace::Share(share) => share * window,
    }
}

/// Where something at `at` belongs once the window has changed size: the same
/// share of the way across it.
pub(super) fn in_new_window(at: Vec2, old: Vec2, new: Vec2) -> Vec2 {
    at / old * new
}

/// Puts panels where they are wanted, as far as the window allows, and says
/// where one a drag let go of ended up.
pub(in crate::widgets) fn place_panels(
    window: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    safe_area: Option<Res<SafeArea>>,
    mut moved: MessageWriter<PanelMoved>,
    mut resized: MessageWriter<PanelResized>,
    dragging: Option<ResMut<Dragging>>,
    mut panels: Query<(
        Entity,
        &mut MoveablePanel,
        &ComputedNode,
        &mut Node,
        &mut Visibility,
    )>,
) {
    let inset = safe_area.map_or_else(SafeArea::default, |area| {
        area.in_ui_pixels(window.resolution.scale_factor(), scale.0)
    });
    let window = interface_area(&window, &scale);
    // Minimised: nowhere to be, so everything stays as it is for coming back.
    if window.min_element() < 1.0 {
        return;
    }
    if let Some(mut dragging) = dragging
        && dragging.window != window
    {
        dragging.window = window;
    }
    for (panel, mut moveable, computed, mut node, mut visibility) in &mut panels {
        // Not laid out yet, so it can't be placed: it stays hidden until it can.
        if computed.size() == Vec2::ZERO {
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        if let Some(old) = moveable.window.replace(window) {
            moveable.at = in_new_window(moveable.at, old, window);
        }
        // A resizable one is never bigger than the window.
        if let Some(wanted) = moveable.size {
            let fits = wanted.min(window).max(Vec2::ZERO);
            if fits != wanted {
                moveable.size = Some(fits);
            }
            let (width, height) = (px(fits.x), px(fits.y));
            if node.width != width || node.height != height {
                node.width = width;
                node.height = height;
            }
        }
        let laid_out = computed.size() * computed.inverse_scale_factor;
        let size = moveable.size.unwrap_or(laid_out);
        if let Some(first) = moveable.first.take() {
            moveable.at = first_place(first, size, window, inset).max(Vec2::ZERO);
        }
        let at = on_screen(moveable.at, size, window);
        if moveable.at != at {
            moveable.at = at;
        }
        if moveable.dropped {
            moveable.dropped = false;
            let share = at / window;
            moved.write(PanelMoved { panel, share });
        }
        if moveable.resized
            && let Some(size) = moveable.size
        {
            moveable.resized = false;
            resized.write(PanelResized { panel, size });
        }
        let (left, top) = (px(at.x), px(at.y));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
}
