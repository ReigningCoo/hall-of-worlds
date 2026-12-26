//! `cargo xtask app-icon`: the game's own icon, a marble gate with a planet
//! inside, from the finished pictures in `tools/art/icon/` into
//! `crates/client/assets/app_icon/`.
//!
//! - `icon-<size>.png`: the window's icon (native) and the web page's
//!   favicons, with rounded corners.
//! - `apple-touch-icon.png`: for phones' home screens, as a full square.
//! - `ios-icon-1024.png`: the iOS app's icon, a full square as App Store
//!   icons must be (`cargo xtask package-ios` puts it in).
//! - `icon.ico`: the Windows program's icon, built into it by the client's
//!   `build.rs`.
//! - `icon.icns`: the Mac app's icon, which `cargo xtask package` puts in
//!   the app on macOS.
//!
//! The wiki's `logo.png` and `favicon.ico` go into `docs/assets/art/`.
//!
//! The pictures are kept in git, so this only needs running again when those
//! in `tools/art/icon/` change. Up to 64 pixels they are drawn simply, by
//! hand: never made by shrinking a larger one, which would be a blur.

mod icns;
mod ico;
mod picture;

use std::fs;
use std::path::Path;
use std::process::ExitCode;

const ART: &str = "tools/art/icon";
const OUT: &str = "crates/client/assets/app_icon";

/// Where the wiki's pictures are.
const WIKI: &str = "docs/assets/art";

/// The width in pixels of each PNG the game and the web page use.
const PNGS: &[u32] = &[16, 24, 32, 48, 64, 128, 256, 512];
/// The sizes Windows picks from for the program's icon.
const ICO_SIZES: &[u32] = &[16, 24, 32, 48, 64, 128, 256];
/// The sizes in the wiki's favicon, and its logo's (drawn at 36 pixels, so this
/// stays sharp on screens with three pixels to one).
const FAVICON_SIZES: &[u32] = &[16, 32, 48];
const WIKI_LOGO: u32 = 128;
/// The size iPhones and iPads ask for, and the picture it is shrunk from.
const APPLE_TOUCH: u32 = 180;
const APPLE_TOUCH_FROM: u32 = 256;
/// The largest: the one size an iOS app's icon is given in, which iOS scales
/// down, and the Mac's largest (512 at twice the pixels).
const LARGEST: u32 = 1024;

/// Makes every picture of the icon.
pub fn make(root: &Path) -> ExitCode {
    println!("==> App icon: {ART} into {OUT}");
    match make_all(root) {
        Ok(count) => {
            println!("==> {count} files written");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("==> FAILED: {error}");
            ExitCode::FAILURE
        }
    }
}

fn make_all(root: &Path) -> Result<usize, String> {
    let art = root.join(ART);
    let write_in = |folder: &str, name: &str, bytes: &[u8]| {
        fs::write(root.join(folder).join(name), bytes).map_err(|e| format!("{folder}/{name}: {e}"))
    };
    let write = |name: &str, bytes: &[u8]| write_in(OUT, name, bytes);
    let mut for_ico = Vec::new();
    let mut for_icns = Vec::new();
    let mut for_favicon = Vec::new();
    for &size in PNGS {
        let png = picture::png(&picture::rounded(&picture::read(&art, size)?))?;
        write(&format!("icon-{size}.png"), &png)?;
        if size == WIKI_LOGO {
            write_in(WIKI, "logo.png", &png)?;
        }
        if FAVICON_SIZES.contains(&size) {
            for_favicon.push((size, png.clone()));
        }
        if let Some(kind) = icns::kind(size) {
            for_icns.push((kind, png.clone()));
        }
        if ICO_SIZES.contains(&size) {
            for_ico.push((size, png));
        }
    }
    let largest = picture::read(&art, LARGEST)?;
    let for_mac = picture::png(&picture::rounded(&largest))?;
    for_icns.extend(icns::kind(LARGEST).map(|kind| (kind, for_mac)));
    write("ios-icon-1024.png", &picture::png(&largest)?)?;
    let touch = picture::shrunk(&picture::read(&art, APPLE_TOUCH_FROM)?, APPLE_TOUCH);
    write("apple-touch-icon.png", &picture::png(&touch)?)?;
    write_in(WIKI, "favicon.ico", &ico::ico(&for_favicon))?;
    write("icon.ico", &ico::ico(&for_ico))?;
    write("icon.icns", &icns::icns(&for_icns))?;
    Ok(PNGS.len() + 6)
}

#[cfg(test)]
mod tests;
