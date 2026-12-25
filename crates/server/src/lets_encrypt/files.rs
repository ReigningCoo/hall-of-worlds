//! What is kept of Let's Encrypt between runs: the account, and the
//! certificate with its key.

use std::path::{Path, PathBuf};
use std::{fs, io};

use bevy::log::warn;
use instant_acme::LetsEncrypt;
use rcgen::KeyPair;
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;

use super::Issuing;
use crate::tls::{Current, certificate_facts, read_pair, write_private};

impl Issuing {
    pub(super) fn certificate_path(&self) -> PathBuf {
        self.folder.join("certificate.pem")
    }

    pub(super) fn key_path(&self) -> PathBuf {
        self.folder.join("key.pem")
    }

    /// The certificate saved by an earlier run, if it is this domain's and from
    /// this service: the settings may have changed since.
    pub(super) fn read_saved(&self) -> Result<Current, String> {
        let account = fs::read_to_string(self.account_path()).unwrap_or_default();
        if is_of(&account, !self.staging) {
            return Err("the saved one is from Let's Encrypt's other service".into());
        }
        let path = self.certificate_path();
        let text =
            |error: &dyn std::fmt::Display| format!("Can't read {}: {error}", path.display());
        let first = CertificateDer::from_pem_file(&path).map_err(|error| text(&error))?;
        let facts = certificate_facts(&first).ok_or_else(|| text(&"not a certificate"))?;
        if !facts.names.contains(&self.domain) {
            return Err("the saved one is for another domain".into());
        }
        read_pair(&path, &self.key_path())
    }

    /// The certificates' key: the one saved, kept as certificates are renewed so
    /// that players who only accept this server's key (`HOW_SERVER_KEY`) still
    /// do, or made (and saved) now.
    pub(super) fn key(&self) -> Result<KeyPair, String> {
        let path = self.key_path();
        match fs::read_to_string(&path) {
            Ok(pem) => match KeyPair::from_pem(&pem) {
                Ok(key) => return Ok(key),
                Err(error) => warn!(
                    "Making a new key, as {} is no good: {error}",
                    path.display()
                ),
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("Can't read {}: {error}", path.display())),
        }
        let key = KeyPair::generate().map_err(|error| error.to_string())?;
        write_private(&path, &key.serialize_pem()).map_err(|error| error.to_string())?;
        Ok(key)
    }

    pub(super) fn account_path(&self) -> PathBuf {
        self.folder.join("account.ron")
    }

    /// Saves a new certificate and reads it back with its key, so a bad one
    /// isn't used.
    pub(super) fn save(&self, chain: &str) -> Result<Current, String> {
        write_private(&self.certificate_path(), chain).map_err(|error| error.to_string())?;
        read_pair(&self.certificate_path(), &self.key_path())
    }
}

/// Let's Encrypt's real service, or its test one.
pub(super) fn service(staging: bool) -> LetsEncrypt {
    match staging {
        true => LetsEncrypt::Staging,
        false => LetsEncrypt::Production,
    }
}

/// Whether a saved account is one of this service's: it names the service's
/// address.
pub(super) fn is_of(account: &str, staging: bool) -> bool {
    account.contains(service(staging).url())
}

/// The folder Let's Encrypt's files go in, within the certificate folder: the
/// test service's in one of their own, as neither is any use to the other.
pub(crate) fn folder_within(folder: &Path, staging: bool) -> PathBuf {
    let folder = folder.join("acme");
    match staging {
        true => folder.join("staging"),
        false => folder,
    }
}
