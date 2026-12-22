//! iOS's safe area: the view's `safeAreaInsets` (the notch or Dynamic
//! Island, the rounded corners, the home indicator), read from the window's
//! UIKit view on the main thread.

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::winit::WINIT_WINDOWS;
use objc2_ui_kit::UIView;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

use super::SafeArea;

/// Reads the safe area each frame: cheap, and it changes as the screen turns.
/// (`NonSendMarker`: UIKit is only for the main thread.)
pub(super) fn read_insets(
    mut area: ResMut<SafeArea>,
    window: Option<Single<Entity, With<PrimaryWindow>>>,
    _main_thread: NonSendMarker,
) {
    let Some(window) = window else {
        return;
    };
    let read = WINIT_WINDOWS.with_borrow(|windows| {
        let window = windows.get_window(*window)?;
        let scale = window.scale_factor() as f32;
        let RawWindowHandle::UiKit(handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: winit's own view for this window, alive while the window is.
        let view: &UIView = unsafe { handle.ui_view.cast::<UIView>().as_ref() };
        let insets = view.safeAreaInsets();
        let area = SafeArea {
            left: insets.left as f32 * scale,
            top: insets.top as f32 * scale,
            right: insets.right as f32 * scale,
            bottom: insets.bottom as f32 * scale,
        };
        Some(area.clear_of_corners())
    });
    if let Some(read) = read {
        area.set_if_neq(read);
    }
}
