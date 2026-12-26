//! `cargo xtask package-android`: the Android app (an APK), built only in CI
//! (the Build and Nightly workflows) as nothing for Android is installed
//! locally.
//!
//! 1. `cargo ndk` builds the client library for 64-bit ARM phones as a shared
//!    library (`cargo rustc --crate-type cdylib`, so desktop builds never link
//!    one), and it is copied into the Gradle project's `jniLibs`.
//! 2. The game's icon goes in as the launcher icon (`app/build/icon-res`).
//! 3. Gradle (`mobile/android/`) puts it in an APK with the game's assets and
//!    signs it: with the release key when `ANDROID_KEYSTORE_BASE64`,
//!    `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and
//!    `ANDROID_KEY_PASSWORD` are all set (GitHub secrets), otherwise with
//!    Android's debug key, which installs but can't update a release-signed
//!    copy.
//!
//! Needs `cargo-ndk`, the Android NDK (`ANDROID_NDK_HOME`), the Android SDK,
//! Java 17 and Gradle (`gradle` on the path).

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use base64::Engine;

use super::{cargo, target_dir, workspace_root};

/// The Android target the app is built for: 64-bit ARM, nearly every phone.
pub const TARGET: &str = "aarch64-linux-android";

/// Android's name for that target's folder of libraries.
const ABI: &str = "arm64-v8a";

/// The oldest Android the app runs on (12), as Bevy's own Android example.
/// Keep it the same as `minSdk` in `mobile/android/app/build.gradle`.
pub const PLATFORM: &str = "31";

/// The four secrets a release-signed APK needs.
const SECRETS: [&str; 4] = [
    "ANDROID_KEYSTORE_BASE64",
    "ANDROID_KEYSTORE_PASSWORD",
    "ANDROID_KEY_ALIAS",
    "ANDROID_KEY_PASSWORD",
];

/// Builds the APK into `android/` in cargo's target folder.
pub fn run() -> ExitCode {
    match build() {
        Ok(apk) => {
            println!("==> Packaged {}", apk.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("==> FAILED: {error}");
            ExitCode::FAILURE
        }
    }
}

fn build() -> Result<PathBuf, String> {
    let root = workspace_root();
    let target = target_dir::target_dir(&root);
    let project = root.join("mobile/android");

    let library = [
        "ndk",
        "--target",
        ABI,
        "--platform",
        PLATFORM,
        "rustc",
        "--package",
        "client",
        "--lib",
        "--release",
        "--locked",
        "--crate-type",
        "cdylib",
    ];
    println!("==> Library: cargo {}", library.join(" "));
    if !cargo(&library) {
        return Err("the client library didn't build".into());
    }
    let built = target.join(TARGET).join("release").join("libclient.so");
    let libs = project.join("app/src/main/jniLibs").join(ABI);
    copy(&built, &libs.join("libclient.so"))?;

    let icon = project.join("app/build/icon-res/mipmap-xxxhdpi/ic_launcher.png");
    copy(
        &root.join("crates/client/assets/app_icon/android-icon-256.png"),
        &icon,
    )?;

    let keystore = release_keystore(&target)?;
    println!("==> APK: gradle assembleRelease");
    let mut gradle = Command::new(if cfg!(windows) {
        "gradle.bat"
    } else {
        "gradle"
    });
    gradle
        .args(["--no-daemon", "assembleRelease"])
        .current_dir(&project);
    if let Some(keystore) = &keystore {
        gradle.env("ANDROID_KEYSTORE_FILE", keystore);
    }
    let built = gradle.status().is_ok_and(|status| status.success());
    if let Some(keystore) = &keystore {
        let _ = fs::remove_file(keystore);
    }
    if !built {
        return Err("gradle assembleRelease failed".into());
    }

    let apk = project.join("app/build/outputs/apk/release/app-release.apk");
    let out = target.join("android").join("hall-of-worlds.apk");
    if let Some(folder) = out.parent()
        && folder.exists()
    {
        fs::remove_dir_all(folder).map_err(|e| e.to_string())?;
    }
    copy(&apk, &out)?;
    Ok(out)
}

/// The release keystore written out from `ANDROID_KEYSTORE_BASE64`, if every
/// secret is set; `None` (the debug key) if none is; an error if only some
/// are, as that is a mistake in setting them up.
fn release_keystore(target: &Path) -> Result<Option<PathBuf>, String> {
    let set: Vec<_> = SECRETS
        .iter()
        .filter(|name| env::var(name).is_ok_and(|value| !value.is_empty()))
        .collect();
    if set.is_empty() {
        println!("==> Signing with the debug key: no release keystore secrets");
        return Ok(None);
    }
    if set.len() < SECRETS.len() {
        let missing: Vec<_> = SECRETS.iter().filter(|name| !set.contains(name)).collect();
        return Err(format!("release signing secrets missing: {missing:?}"));
    }
    let text = env::var(SECRETS[0]).unwrap_or_default();
    // Base64 as `base64` writes it, which may wrap lines.
    let plain: String = text.split_whitespace().collect();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(plain)
        .map_err(|error| format!("{} isn't base64: {error}", SECRETS[0]))?;
    let file = target.join("android-release.keystore");
    fs::create_dir_all(target).map_err(|e| e.to_string())?;
    fs::write(&file, bytes).map_err(|e| format!("can't write the keystore: {e}"))?;
    println!("==> Signing with the release key");
    Ok(Some(file))
}

/// Copies a file, making its folder.
fn copy(from: &Path, to: &Path) -> Result<(), String> {
    let copied: io::Result<()> = to
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::copy(from, to).map(|_| ()));
    copied.map_err(|error| format!("can't copy {} to {}: {error}", from.display(), to.display()))
}
