//! `cargo xtask package-ios`: the iOS app, built only in CI (the Build and
//! Nightly workflows' macOS runners), as it needs a Mac with Xcode.
//!
//! 1. The client library is built as a static library (`cargo rustc
//!    --crate-type staticlib`, so desktop builds never link one) for phones
//!    (`aarch64-apple-ios`) and for the simulator on Apple silicon Macs
//!    (`aarch64-apple-ios-sim`), and copied into `mobile/ios/build/lib/`.
//! 2. The game's icon goes into the asset catalogue (`ios-icon-1024.png`,
//!    without its alpha channel, which App Store Connect refuses).
//! 3. XcodeGen writes the Xcode project from `mobile/ios/project.yml`, and
//!    `xcodebuild` builds the app, linking in the library with the system
//!    libraries rustc says it needs: the simulator's unsigned, and the
//!    phone's either
//!    - signed for App Store Connect (TestFlight) when the secrets
//!      `IOS_CERTIFICATE_P12_BASE64`, `IOS_CERTIFICATE_PASSWORD`,
//!      `IOS_PROFILE_BASE64` and `IOS_TEAM_ID` are set (`archive.rs`): its
//!      build number the UTC time (`build_number.rs`); or
//!    - unsigned without them (forks, or runs without the secrets).
//! 4. Out come, in `ios/` in cargo's target folder, the simulator's
//!    `Hall of Worlds.app` zipped and `hall-of-worlds.ipa` (the phone's app
//!    in `Payload/`, zipped), which `cargo xtask upload-ios` sends to App
//!    Store Connect when signed.
//!
//! Needs macOS, Xcode, XcodeGen (`brew install xcodegen`) and both Rust
//! targets (`rustup target add aarch64-apple-ios aarch64-apple-ios-sim`).

pub(crate) mod api_key;
mod archive;
pub(crate) mod build_number;
pub(crate) mod files;
mod library;
mod profile;
pub(crate) mod secrets;
pub(crate) mod signing;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use super::{target_dir, workspace_root};
use files::{icon, run_in, zip};
use library::library;
use signing::Signing;

/// Phones and iPads: 64-bit ARM.
const DEVICE: &str = "aarch64-apple-ios";
/// The simulator on Apple silicon Macs (GitHub's macOS runners).
const SIMULATOR: &str = "aarch64-apple-ios-sim";
/// The oldest iOS the app runs on. Keep it the same as `deploymentTarget` in
/// `mobile/ios/project.yml`.
const DEPLOYMENT_TARGET: &str = "15.0";
/// The app's folder, named after `PRODUCT_NAME` in `project.yml`.
const APP: &str = "Hall of Worlds.app";
/// The app's bundle id, `PRODUCT_BUNDLE_IDENTIFIER` in `project.yml`.
const BUNDLE_ID: &str = "com.hallofworlds.game";
/// The .ipa's name in `ios/`, which `upload-ios` sends.
pub(crate) const IPA: &str = "hall-of-worlds.ipa";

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
    // Read first, so a mistake in the secrets shows before the long build.
    let signing = Signing::from_env()?;
    let root = workspace_root();
    let target = target_dir::target_dir(&root);
    let project = root.join("mobile/ios");
    let made = project.join("build");
    if made.exists() {
        fs::remove_dir_all(&made).map_err(|e| e.to_string())?;
    }

    let libs = library(DEVICE, &target, &made.join("lib/device"))?;
    library(SIMULATOR, &target, &made.join("lib/simulator"))?;
    icon(
        &root.join("crates/client/assets/app_icon/ios-icon-1024.png"),
        &project.join("Assets.xcassets/AppIcon.appiconset/icon-1024.png"),
    )?;

    println!("==> Project: xcodegen generate");
    let mut xcodegen = Command::new("xcodegen");
    xcodegen.args(["generate", "--spec", "project.yml"]);
    run_in(&mut xcodegen, &project, "xcodegen")?;

    let products = made.join("xcode");
    let ldflags = format!("OTHER_LDFLAGS=$(inherited) -lclient {libs}");
    // A signed phone's app is archived instead (`archive.rs`).
    let sdks: &[&str] = if signing.is_some() {
        &["iphonesimulator"]
    } else {
        &["iphoneos", "iphonesimulator"]
    };
    for sdk in sdks {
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

    let ipa = out.join(IPA);
    match &signing {
        Some(signing) => archive::signed_ipa(signing, &project, &made, &ldflags, &ipa)?,
        None => unsigned_ipa(&products, &made, &ipa)?,
    }
    Ok(vec![simulator, ipa])
}

/// The unsigned phone's app as an .ipa: the app inside a `Payload` folder,
/// zipped.
fn unsigned_ipa(products: &Path, made: &Path, ipa: &Path) -> Result<(), String> {
    let payload = made.join("ipa/Payload");
    fs::create_dir_all(&payload).map_err(|e| e.to_string())?;
    let mut ditto = Command::new("ditto");
    ditto
        .arg(products.join("Release-iphoneos").join(APP))
        .arg(payload.join(APP));
    run_in(&mut ditto, made, "ditto")?;
    zip(&payload, ipa)
}
