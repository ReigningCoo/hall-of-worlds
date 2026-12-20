//! The App Store Connect provisioning profile, from its secret, installed
//! where Xcode looks.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::files::{output, run, write};

/// Installs the provisioning profile under its UUID where Xcode looks for
/// profiles (both the older folder and Xcode 16's), returning the UUID.
pub(super) fn install_profile(folder: &Path, profile: &[u8]) -> Result<String, String> {
    let file = folder.join("profile.mobileprovision");
    write(&file, profile)?;
    let plist = folder.join("profile.plist");
    run(
        Command::new("security")
            .args(["cms", "-D", "-i"])
            .arg(&file)
            .arg("-o")
            .arg(&plist),
        "security cms",
    )?;
    let uuid = output(
        Command::new("/usr/libexec/PlistBuddy")
            .args(["-c", "Print :UUID"])
            .arg(&plist),
        "PlistBuddy",
    )?
    .trim()
    .to_string();
    if uuid.is_empty() || !uuid.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err("the provisioning profile has no UUID".into());
    }
    let home = PathBuf::from(env::var("HOME").map_err(|_| "HOME isn't set")?);
    for place in [
        "Library/MobileDevice/Provisioning Profiles",
        "Library/Developer/Xcode/UserData/Provisioning Profiles",
    ] {
        write(
            &home.join(place).join(format!("{uuid}.mobileprovision")),
            profile,
        )?;
    }
    println!("==> Installed provisioning profile {uuid}");
    Ok(uuid)
}
