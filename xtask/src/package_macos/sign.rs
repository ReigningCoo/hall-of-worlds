//! Signing the Mac's programs: with the Developer ID Application
//! certificate from the secrets (hardened runtime, secure timestamp, no
//! entitlements), or ad hoc without them.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::package_ios::files::{output, run};
use crate::package_ios::secrets;
use crate::package_ios::signing::Keychain;

/// The three secrets signing needs, in the order `MacSigning` takes them.
const SECRETS: [&str; 3] = [
    "MACOS_CERTIFICATE_P12_BASE64",
    "MACOS_CERTIFICATE_PASSWORD",
    "IOS_TEAM_ID",
];

/// The secrets for a signed build.
pub(super) struct MacSigning {
    /// The Developer ID Application certificate and its key, as a .p12.
    p12: Vec<u8>,
    /// The .p12's password.
    password: String,
    /// The Apple Developer team's id, which the certificate names.
    pub team: String,
}

impl MacSigning {
    /// The secrets, if they are set; `None` signs ad hoc (forks, or a run
    /// without them).
    pub fn from_env() -> Result<Option<Self>, String> {
        let Some(values) = secrets::all_or_none(&SECRETS)? else {
            println!("==> Signing ad hoc: no macOS signing secrets");
            return Ok(None);
        };
        let [p12, password, team] = <[String; 3]>::try_from(values)
            .map_err(|_| "the macOS signing secrets weren't read".to_string())?;
        let team = team.trim().to_string();
        if team.is_empty() || !team.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(format!("{} isn't a team id", SECRETS[2]));
        }
        println!("==> Signing with Developer ID for team {team}");
        Ok(Some(Self {
            p12: secrets::decode(SECRETS[0], &p12)?,
            password,
            team,
        }))
    }

    /// The certificate in a keychain of its own in `folder`, deleted when
    /// the keychain is dropped.
    pub fn keychain(&self, folder: &Path) -> Result<Keychain, String> {
        Keychain::create(folder, &self.p12, &self.password)
    }
}

/// What to sign with: the Developer ID identity in a new keychain in
/// `folder` (kept until the returned keychain is dropped), or ad hoc.
pub(super) fn identity(
    signing: Option<&MacSigning>,
    folder: &Path,
) -> Result<(Identity, Option<Keychain>), String> {
    let Some(signing) = signing else {
        return Ok((Identity::AdHoc, None));
    };
    let keychain = signing.keychain(folder)?;
    Ok((Identity::find(&keychain, &signing.team)?, Some(keychain)))
}

/// What the programs are signed with.
pub(super) enum Identity {
    /// Ad hoc: no certificate, so Gatekeeper still blocks it.
    AdHoc,
    /// The Developer ID Application certificate, by its SHA-1, in the
    /// build's keychain.
    DeveloperId { hash: String, keychain: PathBuf },
}

impl Identity {
    /// The team's Developer ID Application identity in the keychain.
    pub fn find(keychain: &Keychain, team: &str) -> Result<Self, String> {
        let listed = output(
            Command::new("security")
                .args(["find-identity", "-v", "-p", "codesigning"])
                .arg(&keychain.path),
            "security find-identity",
        )?;
        let wanted = format!("({team})\"");
        let hash = listed
            .lines()
            .filter(|line| line.contains("\"Developer ID Application: ") && line.contains(&wanted))
            .find_map(|line| line.split_whitespace().nth(1))
            .ok_or_else(|| {
                format!(
                    "MACOS_CERTIFICATE_P12_BASE64 holds no Developer ID Application identity \
                     for team {team}"
                )
            })?;
        Ok(Self::DeveloperId {
            hash: hash.to_string(),
            keychain: keychain.path.clone(),
        })
    }

    /// Signs a lone program, naming it `identifier`.
    pub fn sign_program(&self, program: &Path, identifier: &str) -> Result<(), String> {
        println!("==> Sign: {}", program.display());
        let mut codesign = self.codesign(true);
        codesign.args(["--identifier", identifier]).arg(program);
        run(&mut codesign, "codesign")
    }

    /// Signs the app (its program and the seal over its resources).
    pub fn sign_app(&self, app: &Path) -> Result<(), String> {
        println!("==> Sign: {}", app.display());
        let mut codesign = self.codesign(true);
        codesign.arg(app);
        run(&mut codesign, "codesign")
    }

    /// Signs the .dmg; nothing ad hoc, as Gatekeeper ignores that anyway.
    pub fn sign_file(&self, file: &Path) -> Result<(), String> {
        if let Self::AdHoc = self {
            return Ok(());
        }
        println!("==> Sign: {}", file.display());
        let mut codesign = self.codesign(false);
        codesign.arg(file);
        run(&mut codesign, "codesign")
    }

    /// `codesign` with this identity, the hardened runtime for programs.
    fn codesign(&self, program: bool) -> Command {
        let mut codesign = Command::new("codesign");
        codesign.arg("--force");
        match self {
            Self::AdHoc => {
                codesign.args(["--sign", "-"]);
            }
            Self::DeveloperId { hash, keychain } => {
                codesign.args(["--timestamp", "--sign", hash, "--keychain"]);
                codesign.arg(keychain);
                if program {
                    codesign.args(["--options", "runtime"]);
                }
            }
        }
        codesign
    }
}
