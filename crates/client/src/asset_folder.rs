//! Where Bevy loads the game's assets from.

/// Native debug builds use an `assets` folder beside the executable if there
/// is one (a copy made by `cargo xtask latest`), and otherwise the source
/// folder (an absolute path fixed at compile time), so the debug executable
/// finds them however and wherever it is started.
#[cfg(all(debug_assertions, desktop))]
pub(crate) fn asset_folder() -> String {
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("assets")))
        .filter(|folder| folder.is_dir());
    match beside {
        Some(folder) => folder.to_string_lossy().into_owned(),
        None => concat!(env!("CARGO_MANIFEST_DIR"), "/assets").to_string(),
    }
}

/// Release builds: `assets` next to the executable (native) or the page
/// (web, copied there by Trunk), or in the Mac app's `Contents/Resources`
/// (`mac_app_assets`). On Android Bevy reads them from the APK's own assets
/// instead, whatever this says.
#[cfg(not(all(debug_assertions, desktop)))]
pub(crate) fn asset_folder() -> String {
    mac_app_assets().unwrap_or_else(|| "assets".to_string())
}

/// The assets inside `Hall of Worlds.app` (`cargo xtask package` on macOS
/// puts them in `Contents/Resources/assets`, the program being in
/// `Contents/MacOS`), if the program is running from an app.
#[cfg(all(target_os = "macos", not(debug_assertions)))]
fn mac_app_assets() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let folder = exe.parent()?.parent()?.join("Resources").join("assets");
    folder
        .is_dir()
        .then(|| folder.to_string_lossy().into_owned())
}

/// Not a Mac's release build: never inside an app.
#[cfg(all(not(target_os = "macos"), not(all(debug_assertions, desktop))))]
fn mac_app_assets() -> Option<String> {
    None
}
