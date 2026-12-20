//! `Hall of Worlds.app` put together: `Contents/Info.plist`, the program in
//! `Contents/MacOS`, and the icon and assets in `Contents/Resources`.

use std::fs;
use std::path::Path;

use super::universal::MINIMUM_MACOS;
use super::{APP, CLIENT};
use crate::copy_dir;
use crate::package_ios::build_number;

/// The app's bundle id, the same as the iOS app's.
const BUNDLE_ID: &str = "com.hallofworlds.game";
/// The icon in `Contents/Resources`, named in the plist without `.icns`.
const ICON: &str = "AppIcon";

/// Makes the app at `app` around the universal `program`.
pub(super) fn assemble(root: &Path, program: &Path, app: &Path) -> Result<(), String> {
    println!("==> App: {APP}");
    let contents = app.join("Contents");
    let macos = contents.join("MacOS");
    let resources = contents.join("Resources");
    fs::create_dir_all(&macos).map_err(|e| e.to_string())?;
    fs::create_dir_all(&resources).map_err(|e| e.to_string())?;
    let version = env!("CARGO_PKG_VERSION");
    let plist = info_plist(version, &build_number::now());
    fs::write(contents.join("Info.plist"), plist).map_err(|e| e.to_string())?;
    fs::copy(program, macos.join(CLIENT)).map_err(|e| e.to_string())?;
    let assets = root.join("crates/client/assets");
    fs::copy(
        assets.join("app_icon/icon.icns"),
        resources.join(format!("{ICON}.icns")),
    )
    .map_err(|e| format!("the app's icon (cargo xtask app-icon): {e}"))?;
    copy_dir(&assets, &resources.join("assets")).map_err(|e| e.to_string())
}

/// The app's `Info.plist`: `version` the game's, `build` the build number.
pub(super) fn info_plist(version: &str, build: &str) -> String {
    let pairs = [
        ("CFBundleDevelopmentRegion", "en"),
        ("CFBundleDisplayName", "Hall of Worlds"),
        ("CFBundleExecutable", CLIENT),
        ("CFBundleIconFile", ICON),
        ("CFBundleIdentifier", BUNDLE_ID),
        ("CFBundleInfoDictionaryVersion", "6.0"),
        ("CFBundleName", "Hall of Worlds"),
        ("CFBundlePackageType", "APPL"),
        ("CFBundleShortVersionString", version),
        ("CFBundleVersion", build),
        (
            "LSApplicationCategoryType",
            "public.app-category.role-playing-games",
        ),
        ("LSMinimumSystemVersion", MINIMUM_MACOS),
    ];
    let mut plist = String::from(concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" ",
        "\"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n",
        "<plist version=\"1.0\">\n<dict>\n",
    ));
    for (key, value) in pairs {
        plist.push_str(&format!("\t<key>{key}</key>\n\t<string>{value}</string>\n"));
    }
    // Sharp on Retina screens.
    plist.push_str("\t<key>NSHighResolutionCapable</key>\n\t<true/>\n");
    plist.push_str("</dict>\n</plist>\n");
    plist
}

#[cfg(test)]
mod tests;
