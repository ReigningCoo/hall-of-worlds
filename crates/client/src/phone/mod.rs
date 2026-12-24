//! What phones and tablets (Android and iOS) need of their own: keeping the
//! interface out of the screen's notch and rounded corners (`SafeArea`), and
//! Android's Java side for the rest of the client (`java`). Other modules
//! do their own mobile parts behind `cfg(mobile)`: opening the browser
//! (`common`), the clipboard and the on-screen keyboard (`widgets`), pausing
//! and silence in the background (`system_menu`, `sound`). On other targets
//! this plugin adds nothing.

#[cfg(target_os = "android")]
pub(crate) mod java;
mod safe_area;

#[cfg(mobile)]
mod fit;
#[cfg(target_os = "android")]
mod insets_android;
#[cfg(target_os = "ios")]
mod insets_ios;
#[cfg(target_os = "android")]
mod opened_android;

pub use safe_area::SafeArea;

use bevy::prelude::*;

/// On a document placed by the whole window's measures (the full map, in its
/// middle): the safe area doesn't move it.
#[derive(Component)]
pub struct WholeWindow;

pub struct PhonePlugin;

impl Plugin for PhonePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SafeArea>();
        #[cfg(target_os = "android")]
        app.add_systems(Update, insets_android::read_insets);
        #[cfg(target_os = "ios")]
        app.add_systems(Update, (insets_ios::read_insets, open_pages));
        #[cfg(mobile)]
        app.add_systems(
            PostUpdate,
            fit::fit_documents.before(bevy::ui::UiSystems::Layout),
        );
    }
}

/// Opens the pages asked for (`common::open_in_browser`, `open_login_page`)
/// where UIKit allows, on the main thread.
#[cfg(target_os = "ios")]
fn open_pages(_main_thread: bevy::ecs::system::NonSendMarker) {
    if let Some(main_thread) = objc2_foundation::MainThreadMarker::new() {
        crate::common::open_waiting_pages(main_thread);
    }
}
