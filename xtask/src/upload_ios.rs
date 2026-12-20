//! `cargo xtask upload-ios`: sends the signed `hall-of-worlds.ipa` that
//! `cargo xtask package-ios` made to App Store Connect, where it shows in
//! TestFlight once Apple has processed it. Run by the Build and Nightly
//! workflows after a signed build.
//!
//! Uses `xcrun altool` with an App Store Connect API team key, from the
//! secrets `APP_STORE_CONNECT_KEY_ID`, `APP_STORE_CONNECT_ISSUER_ID` and
//! `APP_STORE_CONNECT_KEY_BASE64` (the .p8, written where altool looks:
//! `~/.appstoreconnect/private_keys/AuthKey_<id>.p8`). Needs macOS and Xcode.

use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use super::package_ios::{IPA, files, secrets};
use super::{target_dir, workspace_root};

/// The three secrets an upload needs, in order.
const SECRETS: [&str; 3] = [
    "APP_STORE_CONNECT_KEY_ID",
    "APP_STORE_CONNECT_ISSUER_ID",
    "APP_STORE_CONNECT_KEY_BASE64",
];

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
    let values = secrets::all_or_none(&SECRETS)?
        .ok_or_else(|| format!("the App Store Connect secrets aren't set: {SECRETS:?}"))?;
    let [id, issuer, key] = <[String; 3]>::try_from(values)
        .map_err(|_| "the App Store Connect secrets weren't read".to_string())?;
    let (id, issuer) = (id.trim().to_string(), issuer.trim().to_string());
    if !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!("{} isn't a key id", SECRETS[0]));
    }
    let ipa = target_dir::target_dir(&workspace_root())
        .join("ios")
        .join(IPA);
    if !ipa.is_file() {
        return Err(format!(
            "no {}: run cargo xtask package-ios first",
            ipa.display()
        ));
    }

    let home = PathBuf::from(env::var("HOME").map_err(|_| "HOME isn't set")?);
    let key_file = home
        .join(".appstoreconnect/private_keys")
        .join(format!("AuthKey_{id}.p8"));
    files::write(&key_file, &secrets::decode(SECRETS[2], &key)?)?;

    println!("==> Uploading {} with xcrun altool", ipa.display());
    let mut altool = Command::new("xcrun");
    altool
        .args(["altool", "--upload-app", "--type", "ios", "--file"])
        .arg(&ipa)
        .args(["--apiKey", &id, "--apiIssuer", &issuer]);
    let ran = altool.status().is_ok_and(|status| status.success());
    let _ = std::fs::remove_file(&key_file);
    if ran {
        Ok(())
    } else {
        Err("xcrun altool failed".into())
    }
}
