//! `cargo xtask upload-ios`: sends the signed `hall-of-worlds.ipa` that
//! `cargo xtask package-ios` made to App Store Connect, where it shows in
//! TestFlight once Apple has processed it. Run by the Build and Nightly
//! workflows after a signed build.
//!
//! Uses `xcrun altool` with an App Store Connect API team key, from the
//! secrets `APP_STORE_CONNECT_KEY_ID`, `APP_STORE_CONNECT_ISSUER_ID` and
//! `APP_STORE_CONNECT_KEY_BASE64` (the .p8, written where altool looks:
//! `~/.appstoreconnect/private_keys/AuthKey_<id>.p8`). Needs macOS and Xcode.

use std::process::{Command, ExitCode};

use super::package_ios::IPA;
use super::package_ios::api_key::{ApiKey, SECRETS};
use super::{target_dir, workspace_root};

/// Uploads the .ipa.
pub fn run() -> ExitCode {
    if !cfg!(target_os = "macos") {
        eprintln!("==> upload-ios needs macOS with Xcode: the Build and Nightly workflows run it");
        return ExitCode::FAILURE;
    }
    match upload() {
        Ok(()) => {
            println!("==> Uploaded to App Store Connect: it shows in TestFlight once processed");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("==> FAILED: {error}");
            ExitCode::FAILURE
        }
    }
}

fn upload() -> Result<(), String> {
    let key = ApiKey::from_env()?
        .ok_or_else(|| format!("the App Store Connect secrets aren't set: {SECRETS:?}"))?;
    let ipa = target_dir::target_dir(&workspace_root())
        .join("ios")
        .join(IPA);
    if !ipa.is_file() {
        return Err(format!(
            "no {}: run cargo xtask package-ios first",
            ipa.display()
        ));
    }

    // altool finds it by its id; deleted when this ends.
    let _key_file = key.write()?;
    println!("==> Uploading {} with xcrun altool", ipa.display());
    let mut altool = Command::new("xcrun");
    altool
        .args(["altool", "--upload-app", "--type", "ios", "--file"])
        .arg(&ipa)
        .args(["--apiKey", &key.id, "--apiIssuer", &key.issuer]);
    if altool.status().is_ok_and(|status| status.success()) {
        Ok(())
    } else {
        Err("xcrun altool failed".into())
    }
}
