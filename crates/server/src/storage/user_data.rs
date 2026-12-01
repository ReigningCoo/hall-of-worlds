//! The folder the operating system keeps this user's program data in, under
//! which the server (`Hall of Worlds/server`) and the client
//! (`Hall of Worlds/client`) keep theirs: `%APPDATA%` on Windows, and the like
//! on macOS and Linux (`dirs`). Android has no such folder for everyone, so
//! there it is the app's own internal data folder, from the `AndroidApp` Bevy
//! keeps once the app has started (`#[bevy_main]`).

use std::path::PathBuf;

/// The user's program data folder, if this system has one.
pub fn user_data_folder() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    {
        bevy::android::ANDROID_APP
            .get()
            .and_then(|app| app.internal_data_path())
    }
    #[cfg(not(target_os = "android"))]
    {
        dirs::data_dir()
    }
}
