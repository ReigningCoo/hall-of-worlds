//! The App Store Connect API team key, from the secrets
//! `APP_STORE_CONNECT_KEY_ID`, `APP_STORE_CONNECT_ISSUER_ID` and
//! `APP_STORE_CONNECT_KEY_BASE64` (the .p8): for `upload-ios` (altool) and
//! for notarizing the Mac's app in `package` (notarytool).

use std::env;
use std::path::PathBuf;

use super::{files, secrets};

/// The three secrets, in order.
pub(crate) const SECRETS: [&str; 3] = [
    "APP_STORE_CONNECT_KEY_ID",
    "APP_STORE_CONNECT_ISSUER_ID",
    "APP_STORE_CONNECT_KEY_BASE64",
];

/// The key, read from the secrets.
pub(crate) struct ApiKey {
    /// The key's id.
    pub id: String,
    /// The issuer's id (the team's, in App Store Connect's Keys page).
    pub issuer: String,
    /// The .p8 file itself.
    key: Vec<u8>,
}

impl ApiKey {
    /// The key, if the secrets are set; `None` if none are; an error if only
    /// some are, or one is wrong.
    pub(crate) fn from_env() -> Result<Option<Self>, String> {
        let Some(values) = secrets::all_or_none(&SECRETS)? else {
            return Ok(None);
        };
        let [id, issuer, key] = <[String; 3]>::try_from(values)
            .map_err(|_| "the App Store Connect secrets weren't read".to_string())?;
        let (id, issuer) = (id.trim().to_string(), issuer.trim().to_string());
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(format!("{} isn't a key id", SECRETS[0]));
        }
        Ok(Some(Self {
            id,
            issuer,
            key: secrets::decode(SECRETS[2], &key)?,
        }))
    }

    /// Writes the .p8 where altool looks for it
    /// (`~/.appstoreconnect/private_keys/AuthKey_<id>.p8`); deleted again
    /// when the returned file is dropped.
    pub(crate) fn write(&self) -> Result<KeyFile, String> {
        let home = PathBuf::from(env::var("HOME").map_err(|_| "HOME isn't set")?);
        let path = home
            .join(".appstoreconnect/private_keys")
            .join(format!("AuthKey_{}.p8", self.id));
        files::write(&path, &self.key)?;
        Ok(KeyFile { path })
    }
}

/// The .p8 written out, deleted when dropped.
pub(crate) struct KeyFile {
    pub path: PathBuf,
}

impl Drop for KeyFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}
