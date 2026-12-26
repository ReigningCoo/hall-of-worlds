//! `cargo xtask app-icon`: the game's own icon, a gate whole on the left and
//! burnt on the right with a planet inside, from the finished pictures in
//! `tools/art/icon/` into `crates/client/assets/app_icon/`.
//!
//! - `icon-<size>.png`: the window's icon (native) and the web page's
//!   favicons. The gate is cut out, with nothing round it.
//! - `apple-touch-icon.png`: for iPhones' home screens, as a full square.
//! - `ios-icon-1024.png`: the iOS app's icon, a full square as App Store
//!   icons must be (`cargo xtask package-ios` puts it in).
//! - `android-icon-256.png`: the Android app's, a full square with room for
//!   phones to cut a circle from (`cargo xtask package-android` puts it in).
//! - `icon.ico`: the Windows program's icon, built into it by the client's
//!   `build.rs`.
//! - `icon.icns`: the Mac app's icon, which `cargo xtask package` puts in
//!   the app on macOS.
//!
//! The wiki's `logo.png` and `favicon.ico` go into `docs/assets/art/`.
//!
//! The pictures are kept in git, so this only needs running again when those
//! in `tools/art/icon/` change. Up to 96 pixels they are drawn simply, each at
//! its own size: never made by shrinking a larger one, which would be a blur.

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
/// The sizes Windows picks from for the program's icon: those it asks for at
/// its usual scalings, as it blurs one it has to stretch or shrink (the
/// taskbar's is 24 pixels, so 36 at 150%).
const ICO_SIZES: &[u32] = &[16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 96, 128, 256];
/// The sizes in the wiki's favicon, and its logo's (drawn at 36 pixels, so this
/// stays sharp on most screens: the drawn icon, clearer that small than the
/// render).
const FAVICON_SIZES: &[u32] = &[16, 32, 48];
const WIKI_LOGO: u32 = 96;
/// The largest: the one size an iOS app's icon is given in, which iOS scales
/// down, and the Mac's largest (512 at twice the pixels).
const LARGEST: u32 = 1024;
/// The full squares, on a dark ground: with corners to round a little, and
/// with room to cut a circle.
const SQUARE: &str = "square";
const ROUND: &str = "round";
/// What phones' icons are shrunk to: iPhones' home screens, and Android's.
const APPLE_TOUCH: u32 = 180;
const ANDROID: u32 = 256;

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
    let gate = |size: u32| picture::png(&picture::read(&art, "icon", size)?);
    let gates = |sizes: &[u32]| -> Result<Vec<_>, String> {
        sizes.iter().map(|&size| Ok((size, gate(size)?))).collect()
    };
    for (size, png) in gates(PNGS)? {
        write(&format!("icon-{size}.png"), &png)?;
    }
    write("icon.ico", &ico::ico(&gates(ICO_SIZES)?))?;
    let mut for_icns = Vec::new();
    for &size in PNGS.iter().chain([&LARGEST]) {
        if let Some(kind) = icns::kind(size) {
            for_icns.push((kind, gate(size)?));
        }
    }
    write("icon.icns", &icns::icns(&for_icns))?;
    write_in(WIKI, "logo.png", &gate(WIKI_LOGO)?)?;
    write_in(WIKI, "favicon.ico", &ico::ico(&gates(FAVICON_SIZES)?))?;

    let square = picture::read(&art, SQUARE, LARGEST)?;
    write("ios-icon-1024.png", &picture::png(&square)?)?;
    let touch = picture::shrunk(&square, APPLE_TOUCH);
    write("apple-touch-icon.png", &picture::png(&touch)?)?;
    let android = picture::shrunk(&picture::read(&art, ROUND, LARGEST)?, ANDROID);
    write(
        &format!("android-icon-{ANDROID}.png"),
        &picture::png(&android)?,
    )?;
    Ok(PNGS.len() + 7)
}

#[cfg(test)]
mod tests;
