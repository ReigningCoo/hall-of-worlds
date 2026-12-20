//! What signing the phone's app needs, from the workflows' secrets, and a
//! certificate in a keychain of its own (the phone's Apple Distribution one,
//! or the Mac's Developer ID one for `package`).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use super::files::{output, run, write};
use super::secrets;

/// The four secrets a signed build needs, in the order `Signing` takes them.
const SECRETS: [&str; 4] = [
    "IOS_CERTIFICATE_P12_BASE64",
    "IOS_CERTIFICATE_PASSWORD",
    "IOS_PROFILE_BASE64",
    "IOS_TEAM_ID",
];

/// The secrets for a signed build.
pub(super) struct Signing {
    /// The certificate and its private key, as a .p12.
    pub p12: Vec<u8>,
    /// The .p12's password.
    pub password: String,
    /// The provisioning profile (`.mobileprovision`).
    pub profile: Vec<u8>,
    /// The Apple Developer team's id.
    pub team: String,
}

impl Signing {
    /// The secrets, if they are set; `None` builds unsigned (forks, or a run
    /// without them).
    pub fn from_env() -> Result<Option<Self>, String> {
        let Some(values) = secrets::all_or_none(&SECRETS)? else {
            println!("==> Building unsigned: no iOS signing secrets");
            return Ok(None);
        };
        let [p12, password, profile, team] = <[String; 4]>::try_from(values)
            .map_err(|_| "the iOS signing secrets weren't read".to_string())?;
        let team = team.trim().to_string();
        if team.is_empty() || !team.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(format!("{} isn't a team id", SECRETS[3]));
        }
        println!("==> Signing for team {team}");
        Ok(Some(Self {
            p12: secrets::decode(SECRETS[0], &p12)?,
            password,
            profile: secrets::decode(SECRETS[2], &profile)?,
            team,
        }))
    }
}

/// A keychain made for this build alone, holding the certificate; deleted
/// again when dropped, so its key never outlives the build.
pub(crate) struct Keychain {
    pub path: PathBuf,
}

impl Keychain {
    /// Makes the keychain in `folder`, imports the certificate (`p12`, with
    /// its password) into it and puts it first in the list codesign
    /// searches. Used by `package-ios` and, for the Mac's Developer ID
    /// certificate, `package`.
    pub(crate) fn create(folder: &Path, p12: &[u8], p12_password: &str) -> Result<Self, String> {
        let path = folder.join("signing.keychain-db");
        let p12_file = folder.join("certificate.p12");
        write(&p12_file, p12)?;
        // Only this build ever opens it, and it is deleted afterwards.
        let password = format!(
            "{:x}{:x}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_nanos()),
            std::process::id()
        );
        let keychain = Self { path };
        let at = keychain.path.to_string_lossy().into_owned();
        let security = |args: &[&str], what: &str| {
            run(
                Command::new("security").args(args),
                &format!("security {what}"),
            )
        };
        security(
            &["create-keychain", "-p", &password, &at],
            "create-keychain",
        )?;
        security(
            &["set-keychain-settings", "-lut", "21600", &at],
            "set-keychain-settings",
        )?;
        security(
            &["unlock-keychain", "-p", &password, &at],
            "unlock-keychain",
        )?;
        let p12_at = p12_file.to_string_lossy().into_owned();
        let imported = security(
            &[
                "import",
                &p12_at,
                "-P",
                p12_password,
                "-A",
                "-t",
                "cert",
                "-f",
                "pkcs12",
                "-k",
                &at,
            ],
            "import",
        );
        std::fs::remove_file(&p12_file).map_err(|e| e.to_string())?;
        imported?;
        // Lets codesign use the key without asking.
        let mut partitions = Command::new("security");
        partitions
            .args([
                "set-key-partition-list",
                "-S",
                "apple-tool:,apple:",
                "-s",
                "-k",
            ])
            .args([&password, &at])
            .stdout(std::process::Stdio::null());
        run(&mut partitions, "security set-key-partition-list")?;
        let listed = output(
            Command::new("security").args(["list-keychains", "-d", "user"]),
            "security list-keychains",
        )?;
        let mut list = vec![at.clone()];
        list.extend(
            listed
                .lines()
                .map(|line| line.trim().trim_matches('"').to_string())
                .filter(|line| !line.is_empty()),
        );
        let mut search = Command::new("security");
        search
            .args(["list-keychains", "-d", "user", "-s"])
            .args(&list);
        run(&mut search, "security list-keychains")?;
        Ok(keychain)
    }
}

impl Drop for Keychain {
    fn drop(&mut self) {
        let _ = Command::new("security")
            .arg("delete-keychain")
            .arg(&self.path)
            .status();
    }
}
