//! `cargo xtask notarize-macos`: has Apple notarize what `package` made on
//! macOS (`xcrun notarytool`, with the App Store Connect key) and staples
//! the tickets on, so Gatekeeper lets the app open, offline too: the app and
//! server zipped, the app stapled, then the .dmg made again, signed,
//! notarized and stapled, and copied into `package/` over the old one.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use super::sign::{self, MacSigning};
use super::{APP, CONTENTS, DMG, dmg, finish, publish};
use crate::package_ios::api_key::{ApiKey, SECRETS};
use crate::package_ios::files::{run as run_tool, zip};
use crate::{target_dir, workspace_root};

/// Notarizes the app and the .dmg.
pub fn run() -> ExitCode {
    if !cfg!(target_os = "macos") {
        eprintln!(
            "==> notarize-macos needs macOS with Xcode: the Build and Nightly workflows run it"
        );
        return ExitCode::FAILURE;
    }
    finish(notarize())
}

fn notarize() -> Result<PathBuf, String> {
    let signing = MacSigning::from_env()?
        .ok_or("the macOS signing secrets aren't set: nothing to notarize")?;
    let key = ApiKey::from_env()?
        .ok_or_else(|| format!("the App Store Connect secrets aren't set: {SECRETS:?}"))?;
    let target = target_dir::target_dir(&workspace_root());
    let made = target.join("macos");
    let contents = made.join(CONTENTS);
    let app = contents.join(APP);
    if !app.is_dir() {
        return Err(format!(
            "no {}: run cargo xtask package first",
            app.display()
        ));
    }
    submit(&key, &contents, &made.join("contents.zip"))?;
    staple(&app)?;

    let (identity, _keychain) = sign::identity(Some(&signing), &made.join("signing"))?;
    let dmg = made.join(DMG);
    dmg::make(&contents, &dmg, &identity)?;
    submit(&key, &dmg, &dmg)?;
    staple(&dmg)?;
    publish(&target, &dmg)
}

/// Sends `what` to Apple and waits for its answer: a folder is zipped into
/// `upload` first, a .dmg sent as it is (`upload` the same file). An error
/// unless Apple accepted it, after printing Apple's log of what was wrong.
fn submit(key: &ApiKey, what: &Path, upload: &Path) -> Result<(), String> {
    if what.is_dir() {
        zip(what, upload)?;
    }
    let key_file = key.write()?;
    let with_key = |command: &mut Command| {
        command.arg("--key").arg(&key_file.path).args([
            "--key-id",
            &key.id,
            "--issuer",
            &key.issuer,
        ]);
    };
    println!("==> Notarize: {} (waiting for Apple)", what.display());
    let mut notarytool = Command::new("xcrun");
    notarytool.args(["notarytool", "submit"]).arg(upload);
    with_key(&mut notarytool);
    notarytool.args(["--wait", "--timeout", "1h", "--output-format", "json"]);
    // Read whether or not it says it failed: an Invalid answer is JSON too.
    let ran = notarytool
        .output()
        .map_err(|error| format!("can't start xcrun notarytool: {error}"))?;
    let answer = String::from_utf8_lossy(&ran.stdout);
    let json: serde_json::Value = serde_json::from_str(answer.trim()).map_err(|_| {
        format!(
            "xcrun notarytool submit failed: {}",
            String::from_utf8_lossy(&ran.stderr).trim()
        )
    })?;
    let status = json["status"].as_str().unwrap_or("unknown");
    println!("==> Notarize: {status}");
    if status == "Accepted" {
        return Ok(());
    }
    if let Some(id) = json["id"].as_str() {
        let mut log = Command::new("xcrun");
        log.args(["notarytool", "log", id]);
        with_key(&mut log);
        let _ = run_tool(&mut log, "xcrun notarytool log");
    }
    Err(format!(
        "Apple didn't notarize {}: {status}",
        what.display()
    ))
}

/// Staples the ticket Apple gave onto an app or a .dmg.
fn staple(what: &Path) -> Result<(), String> {
    println!("==> Staple: {}", what.display());
    let mut stapler = Command::new("xcrun");
    stapler.args(["stapler", "staple"]).arg(what);
    run_tool(&mut stapler, "xcrun stapler staple")
}
