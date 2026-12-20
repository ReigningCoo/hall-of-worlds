//! `cargo xtask package` on macOS: the Mac's release as players get it, a
//! `.dmg` holding `Hall of Worlds.app` and the standalone server.
//!
//! 1. The client and server are built for Apple silicon
//!    (`aarch64-apple-darwin`) and Intel (`x86_64-apple-darwin`), and each
//!    pair joined into one universal program with `lipo` (`universal.rs`).
//! 2. The app is put together (`bundle.rs`): its `Info.plist`, the icon
//!    (`icon.icns`, from `cargo xtask app-icon`) and the assets in
//!    `Contents/Resources/assets`, where the client looks for them.
//! 3. With the secrets `MACOS_CERTIFICATE_P12_BASE64`,
//!    `MACOS_CERTIFICATE_PASSWORD` and `IOS_TEAM_ID` (the Developer ID
//!    Application certificate and the team it belongs to), the app and the
//!    server are signed with the hardened runtime and a secure timestamp
//!    (`sign.rs`). Without them they are signed ad hoc, as the linker does
//!    anyway, which Gatekeeper still blocks.
//! 4. The `.dmg` (`dmg.rs`), with a link to Applications, is signed the
//!    same way and copied into `package/` in cargo's target folder as
//!    `hall-of-worlds.dmg`, the only file there on a Mac (an artifact's zip
//!    would lose the app's links and permissions). The app itself is left in
//!    `macos/` beside it.
//!
//! `cargo xtask notarize-macos` then has Apple notarize the app and server
//! with the App Store Connect key (`APP_STORE_CONNECT_*`, as `upload-ios`'s),
//! staples the app, and makes, signs, notarizes and staples the .dmg again
//! (`notarize.rs`): a step of its own, so the Nightly workflow can let it
//! fail and still keep the signed build.
//!
//! Needs macOS with Xcode's command line tools and both Rust targets
//! (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`).

mod bundle;
mod dmg;
mod notarize;
mod sign;
mod universal;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::{target_dir, workspace_root};
use sign::MacSigning;

pub use notarize::run as notarize;

/// The app's folder.
pub(crate) const APP: &str = "Hall of Worlds.app";
/// The client's program, in `Contents/MacOS`.
const CLIENT: &str = "hall-of-worlds";
/// The standalone server's program, beside the app in the .dmg.
const SERVER: &str = "hall-of-worlds-server";
/// The .dmg's name in `package/`.
pub(crate) const DMG: &str = "hall-of-worlds.dmg";
/// The .dmg's contents in `macos/`, also its name when opened.
const CONTENTS: &str = "Hall of Worlds";

/// Builds the .dmg.
pub fn run() -> ExitCode {
    finish(build())
}

/// Says how it went.
fn finish(made: Result<PathBuf, String>) -> ExitCode {
    match made {
        Ok(dmg) => {
            println!("==> Packaged {}", dmg.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("==> FAILED: {error}");
            ExitCode::FAILURE
        }
    }
}

fn build() -> Result<PathBuf, String> {
    // Read first, so a mistake in the secrets shows before the long build.
    let signing = MacSigning::from_env()?;
    let root = workspace_root();
    let target = target_dir::target_dir(&root);
    let made = target.join("macos");
    clear(&made)?;

    let programs = universal::build(&target, &made.join("universal"), &[CLIENT, SERVER])?;
    let contents = made.join(CONTENTS);
    fs::create_dir_all(&contents).map_err(|e| e.to_string())?;
    let app = contents.join(APP);
    bundle::assemble(&root, &programs.join(CLIENT), &app)?;
    let server = contents.join(SERVER);
    fs::copy(programs.join(SERVER), &server).map_err(|e| e.to_string())?;

    let (identity, _keychain) = sign::identity(signing.as_ref(), &made.join("signing"))?;
    identity.sign_program(&server, "com.hallofworlds.server")?;
    identity.sign_app(&app)?;
    dmg::make(&contents, &made.join(DMG), &identity)?;
    publish(&target, &made.join(DMG))
}

/// Copies the .dmg into `package/`, emptied first, returning where.
fn publish(target: &Path, dmg: &Path) -> Result<PathBuf, String> {
    let package = target.join("package");
    clear(&package)?;
    let out = package.join(DMG);
    fs::copy(dmg, &out).map_err(|e| e.to_string())?;
    Ok(out)
}

/// Empties a folder, making it if need be.
fn clear(folder: &Path) -> Result<(), String> {
    if folder.exists() {
        fs::remove_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))
}
