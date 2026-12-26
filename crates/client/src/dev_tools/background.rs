//! `HOW_DEBUG_BACKGROUND`: open behind every other window, without taking the
//! keyboard, so a copy started for development doesn't get what someone is
//! typing or clicking elsewhere. On by default with a `HOW_DEBUG_TITLE`;
//! `false` opens in front as usual. Clicking the window still brings it
//! forward.

use bevy::prelude::*;
use bevy::window::{Monitor, PrimaryMonitor, PrimaryWindow, WindowLevel, WindowPosition};

use super::window::{WindowStart, asked_window};
use crate::common::{DisplayChoice, DisplayInUse, InBackground, RememberWindow};

const VARIABLE: &str = "HOW_DEBUG_BACKGROUND";

/// Room left for the window's title bar and the taskbar, in logical pixels.
const BARS: f32 = 80.0;

/// Where the window is made, as Windows shows a new one in front of the others
/// even without the keyboard: it is only moved into sight once at the back.
const OFF_SCREEN: IVec2 = IVec2::splat(-20_000);

/// After `window::add`, whose `HOW_DEBUG_WINDOW` says where the window goes.
pub(super) fn add(app: &mut App) {
    let title = std::env::var(super::title::VARIABLE).ok();
    if !server::option_on(VARIABLE, has_title(title.as_deref())) {
        return;
    }
    app.insert_resource(InBackground(true))
        .add_systems(Update, send_to_back);
    let asked = asked_window();
    if asked.is_none() {
        // Never as saved: Windows activates a window it maximises or shows
        // full screen. As large as the screen allows instead.
        app.insert_resource(DisplayInUse(DisplayChoice::default()))
            .insert_resource(RememberWindow(false))
            .add_systems(Update, fill_monitor.before(send_to_back));
    }
    let world = app.world_mut();
    let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
    let Ok(mut window) = windows.single_mut(world) else {
        return;
    };
    window.focused = false;
    // (Maximised and full screen come to the front whatever is done here.)
    if cfg!(windows) && matches!(asked, None | Some(WindowStart::Windowed(..))) {
        let place = std::mem::replace(&mut window.position, WindowPosition::At(OFF_SCREEN));
        if asked.is_some() {
            app.insert_resource(Place(place))
                .add_systems(Update, put_in_place.before(send_to_back));
        }
    }
}

/// Whether there is a title marking this as a development copy.
fn has_title(title: Option<&str>) -> bool {
    title.is_some_and(|title| !title.trim().is_empty())
}

/// Where a window of a size asked for goes, once it is at the back.
#[derive(Resource)]
struct Place(WindowPosition);

/// Puts the window behind the others, the frame after `app_icon` shows it (asked
/// for before that, showing it brings it back to the front). On Windows this
/// moves it once, not for good.
fn send_to_back(mut window: Single<&mut Window, With<PrimaryWindow>>) {
    if window.visible && !is_at_back(&window) {
        window.window_level = WindowLevel::AlwaysOnBottom;
    }
}

/// Whether `send_to_back` has run, in an earlier frame.
fn is_at_back(window: &Window) -> bool {
    window.window_level == WindowLevel::AlwaysOnBottom
}

/// The frame after `send_to_back`: into sight, once.
fn put_in_place(
    mut commands: Commands,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    place: Option<Res<Place>>,
) {
    if let Some(place) = place.filter(|_| is_at_back(&window)) {
        window.position = place.0;
        commands.remove_resource::<Place>();
    }
}

/// The frame after `send_to_back`, and once the monitors are known: on the main
/// one, about as large as it is, once.
fn fill_monitor(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    monitor: Option<Single<&Monitor, With<PrimaryMonitor>>>,
    mut done: Local<bool>,
) {
    let Some(monitor) = monitor.filter(|_| is_at_back(&window) && !*done) else {
        return;
    };
    *done = true;
    let physical = UVec2::new(monitor.physical_width, monitor.physical_height);
    let size = room_on(physical, monitor.scale_factor as f32);
    window.position = WindowPosition::At(monitor.physical_position);
    window.resolution.set(size.x, size.y);
}

/// The size, in logical pixels, of a window filling a monitor but for its bars.
fn room_on(physical: UVec2, scale: f32) -> Vec2 {
    physical.as_vec2() / scale - Vec2::new(0.0, BARS)
}

#[cfg(test)]
mod tests;
