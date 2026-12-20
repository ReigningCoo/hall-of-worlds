//! The .dmg players download: the app, the server and a link to
//! Applications to drag the app onto.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::sign::Identity;
use crate::package_ios::files::run;

/// The link to Applications in the contents.
const APPLICATIONS: &str = "Applications";

/// Makes `dmg` from the `contents` folder with the link to Applications,
/// and signs it.
pub(super) fn make(contents: &Path, dmg: &Path, identity: &Identity) -> Result<(), String> {
    let link = contents.join(APPLICATIONS);
    let mut ln = Command::new("ln");
    ln.args(["-s", "/Applications"]).arg(&link);
    run(&mut ln, "ln")?;
    println!("==> Disk image: {}", dmg.display());
    let mut hdiutil = Command::new("hdiutil");
    hdiutil
        .args(["create", "-volname", "Hall of Worlds", "-fs", "HFS+"])
        .args(["-format", "UDZO", "-ov", "-srcfolder"])
        .arg(contents)
        .arg(dmg);
    let made = run(&mut hdiutil, "hdiutil create");
    // Out again, so the contents can be zipped for notarizing.
    fs::remove_file(&link).map_err(|e| e.to_string())?;
    made?;
    identity.sign_file(dmg)
}
