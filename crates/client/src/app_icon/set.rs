//! Giving the window its icon, once winit has made the window.
//!
//! Bevy has no setting for a window's icon, so this asks winit directly. On
//! Windows the icon comes from the program file itself (put there by
//! `build.rs`), at just the sizes the title bar and the taskbar show, as
//! Windows would blur any other to fit. Elsewhere it is a PNG built into the program. macOS
//! ignores window icons (only an app bundle has one).
//!
//! On Windows the window is made hidden (`main`) and shown here, with its icon:
//! the taskbar can keep a blank one for a window that had none when it appeared.

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::winit::WINIT_WINDOWS;
use winit::window::{Icon, Window as WinitWindow};

/// Sets the icon on the first frame the window exists, then never again, and
/// shows the window, even if there was no icon to be had.
pub(super) fn set_window_icon(
    window: Option<Single<(Entity, &mut Window), With<PrimaryWindow>>>,
    mut done: Local<bool>,
    // On the main thread, where winit's windows are.
    _main_thread: NonSendMarker,
) {
    let Some(window) = window.filter(|_| !*done) else {
        return;
    };
    let (entity, mut window) = window.into_inner();
    WINIT_WINDOWS.with_borrow(|windows| {
        let Some(winit) = windows.get_window(entity) else {
            return;
        };
        *done = true;
        if let Err(error) = set_icons(winit) {
            warn!("No window icon: {error}");
        }
        window.visible = true;
    });
}

/// Gives the window its icons from the program file's resources (id 1, as
/// `build.rs` gives it): the taskbar's is 24 pixels wide and the title bar's
/// 16, times the screen's scaling.
#[cfg(windows)]
fn set_icons(window: &WinitWindow) -> Result<(), String> {
    use winit::dpi::{LogicalSize, PhysicalSize};
    use winit::platform::windows::{IconExtWindows, WindowExtWindows};

    let icon = |width: u32| {
        let size: PhysicalSize<u32> =
            LogicalSize::new(width, width).to_physical(window.scale_factor());
        Icon::from_resource(1, Some(size)).map_err(|e| e.to_string())
    };
    window.set_taskbar_icon(Some(icon(24)?));
    window.set_window_icon(Some(icon(16)?));
    Ok(())
}

/// Gives the window its icon.
#[cfg(not(windows))]
fn set_icons(window: &WinitWindow) -> Result<(), String> {
    window.set_window_icon(Some(icon()?));
    Ok(())
}

/// The icon from a PNG built into the program.
#[cfg(not(windows))]
fn icon() -> Result<Icon, String> {
    use bevy::asset::RenderAssetUsages;
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};

    const PNG: &[u8] = include_bytes!("../../assets/app_icon/icon-128.png");
    let image = Image::from_buffer(
        PNG,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::MAIN_WORLD,
    )
    .map_err(|e| e.to_string())?;
    let rgba = image
        .try_into_dynamic()
        .map_err(|e| e.to_string())?
        .into_rgba8();
    let (width, height) = rgba.dimensions();
    Icon::from_rgba(rgba.into_raw(), width, height).map_err(|e| e.to_string())
}
