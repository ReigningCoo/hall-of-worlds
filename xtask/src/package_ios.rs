//! `cargo xtask package-ios [--simulator]`: the iOS app. It needs a Mac with
//! Xcode, so it is mostly built in CI (the Build and Nightly workflows' macOS
//! runners).
//!
//! 1. The client library is built as a static library (`cargo rustc
//!    --crate-type staticlib`, so desktop builds never link one) for phones
//!    (`aarch64-apple-ios`) and for the simulator on the kind of Mac this
//!    runs on (`simulator.rs`: `aarch64-apple-ios-sim` on Apple silicon,
//!    `x86_64-apple-ios` on Intel), and copied into `mobile/ios/build/lib/`.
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
//! With `--simulator`, only the simulator's app is made: no library for
//! phones, no .ipa, and the secrets aren't read.
//!
//! Needs macOS, Xcode, XcodeGen (`brew install xcodegen`) and the Rust
//! targets it builds (`rustup target add aarch64-apple-ios` and the
//! simulator's).

pub(crate) mod api_key;
mod archive;
pub(crate) mod build_number;
pub(crate) mod files;
mod library;
mod profile;
pub(crate) mod secrets;
pub(crate) mod signing;
mod simulator;
#[cfg(test)]
mod tests;

use std::env::consts::ARCH;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use super::{target_dir, workspace_root};
use files::{icon, run_in, zip};
use library::library;
use signing::Signing;
use simulator::Simulator;

/// Phones and iPads: 64-bit ARM.
const DEVICE: &str = "aarch64-apple-ios";
/// The oldest iOS the app runs on. Keep it the same as `deploymentTarget` in
/// `mobile/ios/project.yml`.
const DEPLOYMENT_TARGET: &str = "15.0";
/// The app's folder, named after `PRODUCT_NAME` in `project.yml`.
const APP: &str = "Hall of Worlds.app";
/// The app's bundle id, `PRODUCT_BUNDLE_IDENTIFIER` in `project.yml`.
const BUNDLE_ID: &str = "com.hallofworlds.game";
/// The .ipa's name in `ios/`, which `upload-ios` sends.
pub(crate) const IPA: &str = "hall-of-worlds.ipa";

/// Builds the simulator's app, and the phone's unless `--simulator` is given,
/// into `ios/` in cargo's target folder.
pub fn run(args: &[String]) -> ExitCode {
    let simulator_only = match simulator_only(args) {
        Ok(only) => only,
        Err(error) => {
            eprintln!("==> FAILED: {error}");
            return ExitCode::FAILURE;
        }
    };
    if !cfg!(target_os = "macos") {
        eprintln!(
            "==> package-ios needs macOS with Xcode and XcodeGen: the Build and Nightly \
             workflows build it on GitHub's macOS runners"
        );
        return ExitCode::FAILURE;
    }
    match build(simulator_only) {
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

/// Whether the arguments ask for the simulator's app alone.
fn simulator_only(args: &[String]) -> Result<bool, String> {
    match args {
        [] => Ok(false),
        [only] if only == "--simulator" => Ok(true),
        _ => Err(format!(
            "package-ios takes only --simulator, not {}",
            args.join(" ")
        )),
    }
}

fn build(simulator_only: bool) -> Result<Vec<PathBuf>, String> {
    // Read first, so a mistake in the secrets shows before the long build.
    let signing = if simulator_only {
        None
    } else {
        Signing::from_env()?
    };
    let mac = Simulator::for_mac(ARCH);
    let root = workspace_root();
    let target = target_dir::target_dir(&root);
    let project = root.join("mobile/ios");
    let made = project.join("build");
    if made.exists() {
        fs::remove_dir_all(&made).map_err(|e| e.to_string())?;
    }

    // The system libraries to link are the phone's when it is built, as both
    // need the same ones.
    let device_libs = if simulator_only {
        None
    } else {
        Some(library(DEVICE, &target, &made.join("lib/device"))?)
    };
    let simulator_libs = library(mac.triple, &target, &made.join("lib/simulator"))?;
    let libs = device_libs.unwrap_or(simulator_libs);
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
    let sdks: &[&str] = if simulator_only || signing.is_some() {
        &["iphonesimulator"]
    } else {
        &["iphoneos", "iphonesimulator"]
    };
    for &sdk in sdks {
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
            .arg(&ldflags);
        if sdk == "iphonesimulator" {
            xcodebuild.args(mac.archs);
        }
        xcodebuild.arg("build");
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

    if simulator_only {
        return Ok(vec![simulator]);
    }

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
