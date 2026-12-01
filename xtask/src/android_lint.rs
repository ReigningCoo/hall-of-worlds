//! The client linted for Android, as part of `lint` and `test`, only where
//! the Android NDK is installed (`ANDROID_NDK_HOME` set) with `cargo-ndk`:
//! its C code (ring's) needs the NDK's compiler. Elsewhere it is skipped with
//! a note, as the owner builds Android only in CI.

use std::env;
use std::process::ExitCode;

use super::cargo;
use super::package_android::PLATFORM;

/// Clippy for the client on Android, or a note that it was skipped.
pub fn check() -> ExitCode {
    if env::var_os("ANDROID_NDK_HOME").is_none() {
        println!("==> Lint (Android): skipped, ANDROID_NDK_HOME isn't set (CI builds Android)");
        return ExitCode::SUCCESS;
    }
    let args = [
        "ndk",
        "--target",
        "arm64-v8a",
        "--platform",
        PLATFORM,
        "clippy",
        "--package",
        "client",
        "--",
        "-D",
        "warnings",
    ];
    println!("==> Lint (Android): cargo {}", args.join(" "));
    if cargo(&args) {
        ExitCode::SUCCESS
    } else {
        eprintln!("==> FAILED: Lint (Android)");
        ExitCode::FAILURE
    }
}
