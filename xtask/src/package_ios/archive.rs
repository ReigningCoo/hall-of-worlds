//! The phone's app signed for App Store Connect (TestFlight): archived with
//! manual signing, then exported as an .ipa.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::files::{copy, run_in, write};
use super::profile::install_profile;
use super::signing::{Keychain, Signing};
use super::{BUNDLE_ID, build_number};

/// Builds, signs and exports the phone's app into `ipa`.
pub(super) fn signed_ipa(
    signing: &Signing,
    project: &Path,
    made: &Path,
    ldflags: &str,
    ipa: &Path,
) -> Result<(), String> {
    let folder = made.join("signing");
    let keychain = Keychain::create(&folder, &signing.p12, &signing.password)?;
    let profile = install_profile(&folder, &signing.profile)?;
    let build = build_number::now();
    let archive = made.join("HallOfWorlds.xcarchive");

    println!("==> App: xcodebuild archive, signed, build {build}");
    let mut xcodebuild = Command::new("xcodebuild");
    xcodebuild
        .args([
            "-project",
            "HallOfWorlds.xcodeproj",
            "-scheme",
            "HallOfWorlds",
        ])
        .args(["-configuration", "Release", "-sdk", "iphoneos"])
        .args(["-destination", "generic/platform=iOS", "-quiet"])
        .arg("-archivePath")
        .arg(&archive)
        .args([
            "CODE_SIGNING_ALLOWED=YES",
            "CODE_SIGNING_REQUIRED=YES",
            "CODE_SIGN_STYLE=Manual",
            "CODE_SIGN_IDENTITY=Apple Distribution",
        ])
        .arg(format!("DEVELOPMENT_TEAM={}", signing.team))
        .arg(format!("PROVISIONING_PROFILE_SPECIFIER={profile}"))
        .arg(format!(
            "OTHER_CODE_SIGN_FLAGS=--keychain \"{}\"",
            keychain.path.display()
        ))
        .arg(format!("CURRENT_PROJECT_VERSION={build}"))
        .arg(ldflags)
        .arg("archive");
    run_in(&mut xcodebuild, project, "xcodebuild archive")?;

    println!("==> App: xcodebuild -exportArchive for App Store Connect");
    let options = folder.join("ExportOptions.plist");
    write(&options, export_options(&signing.team, &profile).as_bytes())?;
    let exported = made.join("export");
    let mut export = Command::new("xcodebuild");
    export
        .arg("-exportArchive")
        .arg("-archivePath")
        .arg(&archive)
        .arg("-exportPath")
        .arg(&exported)
        .arg("-exportOptionsPlist")
        .arg(&options);
    run_in(&mut export, project, "xcodebuild -exportArchive")?;
    drop(keychain);

    let found = fs::read_dir(&exported)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|ext| ext == "ipa"))
        .ok_or("xcodebuild exported no .ipa")?;
    copy(&found, ipa)
}

/// What `-exportArchive` is to make: an App Store Connect upload, signed by
/// hand with the Apple Distribution certificate and the given profile.
fn export_options(team: &str, profile: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>method</key>
	<string>app-store-connect</string>
	<key>destination</key>
	<string>export</string>
	<key>teamID</key>
	<string>{team}</string>
	<key>signingStyle</key>
	<string>manual</string>
	<key>signingCertificate</key>
	<string>Apple Distribution</string>
	<key>provisioningProfiles</key>
	<dict>
		<key>{BUNDLE_ID}</key>
		<string>{profile}</string>
	</dict>
	<key>manageAppVersionAndBuildNumber</key>
	<false/>
	<key>uploadSymbols</key>
	<true/>
</dict>
</plist>
"#
    )
}
