//! `cargo xtask package-ios`: the iOS app, built only in CI (the Build and
//! Nightly workflows' macOS runners), as it needs a Mac with Xcode.
//!
//! 1. The client library is built as a static library (`cargo rustc
//!    --crate-type staticlib`, so desktop builds never link one) for phones
//!    (`aarch64-apple-ios`) and for the simulator on Apple silicon Macs
//!    (`aarch64-apple-ios-sim`), and copied into `mobile/ios/build/lib/`.
//! 2. The game's icon goes into the asset catalogue (`ios-icon-1024.png`).
//! 3. XcodeGen writes the Xcode project from `mobile/ios/project.yml`, and
//!    `xcodebuild` builds the app for each, unsigned, linking in the library
//!    with the system libraries rustc says it needs.
//! 4. Out come, in `ios/` in cargo's target folder, the simulator's
//!    `Hall of Worlds.app` zipped and an unsigned `.ipa` (the phone's app in
//!    `Payload/`, zipped), to be signed later once there is an Apple Developer
//!    account.
//!
//! Needs macOS, Xcode, XcodeGen (`brew install xcodegen`) and both Rust
//! targets (`rustup target add aarch64-apple-ios aarch64-apple-ios-sim`).

use std::env;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use super::{target_dir, workspace_root};

/// Phones and iPads: 64-bit ARM.
const DEVICE: &str = "aarch64-apple-ios";
/// The simulator on Apple silicon Macs (GitHub's macOS runners).
const SIMULATOR: &str = "aarch64-apple-ios-sim";
/// The oldest iOS the app runs on. Keep it the same as `deploymentTarget` in
/// `mobile/ios/project.yml`.
const DEPLOYMENT_TARGET: &str = "15.0";
/// The app's folder, named after `PRODUCT_NAME` in `project.yml`.
const APP: &str = "Hall of Worlds.app";
/// What the game needs from the system, if rustc's own list can't be read
/// (cargo had nothing to build, so printed nothing).
const FALLBACK_LIBS: &str = "-framework Foundation -framework UIKit -framework Metal \
     -framework QuartzCore -framework CoreGraphics -framework CoreFoundation \
     -framework AudioToolbox -framework CoreAudio -framework AVFoundation \
     -framework GameController -framework Security -framework SystemConfiguration \
     -lobjc -liconv -lSystem -lc -lm";

/// Builds both into `ios/` in cargo's target folder.
pub fn run() -> ExitCode {
    if !cfg!(target_os = "macos") {
        eprintln!(
            "==> package-ios needs macOS with Xcode and XcodeGen: the Build and Nightly \
             workflows build it on GitHub's macOS runners"
        );
        return ExitCode::FAILURE;
    }
    match build() {
        Ok(files) => {
            for file in files {
                println!("==> Packaged {}", file.display());
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("==> FAILED: {error}");
            ExitCode::FAILURE
        }
    }
}

fn build() -> Result<Vec<PathBuf>, String> {
    let root = workspace_root();
    let target = target_dir::target_dir(&root);
    let project = root.join("mobile/ios");
    let made = project.join("build");
    if made.exists() {
        fs::remove_dir_all(&made).map_err(|e| e.to_string())?;
    }

    let libs = library(DEVICE, &target, &made.join("lib/device"))?;
    library(SIMULATOR, &target, &made.join("lib/simulator"))?;
    copy(
        &root.join("crates/client/assets/app_icon/ios-icon-1024.png"),
        &project.join("Assets.xcassets/AppIcon.appiconset/icon-1024.png"),
    )?;

    println!("==> Project: xcodegen generate");
    let mut xcodegen = Command::new("xcodegen");
    xcodegen.args(["generate", "--spec", "project.yml"]);
    run_in(&mut xcodegen, &project, "xcodegen")?;

    let products = made.join("xcode");
    let ldflags = format!("OTHER_LDFLAGS=$(inherited) -lclient {libs}");
    for sdk in ["iphoneos", "iphonesimulator"] {
        println!("==> App: xcodebuild for {sdk}");
        let mut xcodebuild = Command::new("xcodebuild");
        xcodebuild
            .args([
                "-project",
                "HallOfWorlds.xcodeproj",
                "-target",
                "HallOfWorlds",
            ])
            .args(["-configuration", "Release", "-sdk", sdk, "-quiet"])
            .arg(format!("SYMROOT={}", products.display()))
            .arg(&ldflags)
            .arg("build");
        run_in(&mut xcodebuild, &project, "xcodebuild")?;
    }

    let out = target.join("ios");
    if out.exists() {
        fs::remove_dir_all(&out).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;

    let simulator = out.join("hall-of-worlds-simulator.zip");
    zip(
        &products.join("Release-iphonesimulator").join(APP),
        &simulator,
    )?;

    // An .ipa is the app inside a `Payload` folder, zipped.
    let payload = made.join("ipa/Payload");
    fs::create_dir_all(&payload).map_err(|e| e.to_string())?;
    let mut ditto = Command::new("ditto");
    ditto
        .arg(products.join("Release-iphoneos").join(APP))
        .arg(payload.join(APP));
    run_in(&mut ditto, &made, "ditto")?;
    let ipa = out.join("hall-of-worlds.ipa");
    zip(&payload, &ipa)?;
    Ok(vec![simulator, ipa])
}

/// Builds the client as a static library for `triple` and copies it into
/// `into`, returning the system libraries and frameworks rustc says it needs
/// (`--print native-static-libs`), echoing cargo's output as it goes.
fn library(triple: &str, target: &Path, into: &Path) -> Result<String, String> {
    let args = [
        "rustc",
        "--package",
        "client",
        "--lib",
        "--release",
        "--locked",
        "--target",
        triple,
        "--crate-type",
        "staticlib",
        "--",
        "--print",
        "native-static-libs",
    ];
    println!("==> Library: cargo {}", args.join(" "));
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut child = Command::new(cargo)
        .args(args)
        .env("IPHONEOS_DEPLOYMENT_TARGET", DEPLOYMENT_TARGET)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("can't start cargo: {e}"))?;
    let mut libs = None;
    if let Some(stderr) = child.stderr.take() {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            eprintln!("{line}");
            if let Some(found) = plain(&line).split("native-static-libs:").nth(1) {
                libs = Some(found.trim().to_string());
            }
        }
    }
    let built = child.wait().is_ok_and(|status| status.success());
    if !built {
        return Err(format!("the client library didn't build for {triple}"));
    }
    let library = target.join(triple).join("release").join("libclient.a");
    copy(&library, &into.join("libclient.a"))?;
    Ok(libs.unwrap_or_else(|| {
        println!("==> rustc printed no native libraries: linking the usual ones");
        FALLBACK_LIBS.to_string()
    }))
}

/// A line of cargo's output without its colours: in CI cargo colours its
/// notes, and an escape code left on the last library (`-lm\x1b[0m`) makes
/// the linker look for a library that isn't there.
fn plain(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // An escape code runs to its first letter (`m` for colours).
            for end in chars.by_ref() {
                if end.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Zips a file or folder as Finder would, keeping the folder itself.
fn zip(from: &Path, to: &Path) -> Result<(), String> {
    let mut ditto = Command::new("ditto");
    ditto
        .args(["-c", "-k", "--sequesterRsrc", "--keepParent"])
        .arg(from)
        .arg(to);
    let folder = from.parent().unwrap_or(from);
    run_in(&mut ditto, folder, "ditto")
}

/// Runs a program in a folder, an error naming it if it fails.
fn run_in(command: &mut Command, folder: &Path, name: &str) -> Result<(), String> {
    let ran = command
        .current_dir(folder)
        .status()
        .is_ok_and(|status| status.success());
    if ran {
        Ok(())
    } else {
        Err(format!("{name} failed"))
    }
}

/// Copies a file, making its folder.
fn copy(from: &Path, to: &Path) -> Result<(), String> {
    to.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::copy(from, to).map(|_| ()))
        .map_err(|error| format!("can't copy {} to {}: {error}", from.display(), to.display()))
}
