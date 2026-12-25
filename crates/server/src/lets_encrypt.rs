//! Getting and renewing a certificate from Let's Encrypt.
//!
//! Let's Encrypt checks that a server answers for its domain by connecting to
//! the domain's port 443 and asking, during the TLS handshake, for a special
//! certificate made for this order (TLS-ALPN-01), so no other port is needed.
//! Until it has given a certificate, and if that one ever runs out, `tls` uses
//! the self-signed one.

use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use bevy::prelude::*;
use rustls::sign::CertifiedKey;
use time::OffsetDateTime;

use crate::tls::{Current, create_private_folder};

mod files;
mod order;

pub(crate) use files::folder_within;

/// What a TLS client offers when it is checking a domain.
pub(crate) const DOMAIN_CHECK_PROTOCOL: &[u8] = b"acme-tls/1";

/// How long to wait after failing before trying again, at first, and at most.
/// Let's Encrypt allows only a few failures an hour.
const FIRST_RETRY: Duration = Duration::from_secs(60 * 60);
const LAST_RETRY: Duration = Duration::from_secs(24 * 60 * 60);

/// The most to sleep with a certificate that needs nothing yet.
const CHECK_AT_LEAST_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// Whether a finished handshake was only a domain being checked, with nothing
/// more to come.
pub(crate) fn is_domain_check(protocol: Option<&[u8]>) -> bool {
    protocol == Some(DOMAIN_CHECK_PROTOCOL)
}

/// The state of getting a certificate, shared with the TLS handshakes.
#[derive(Debug)]
pub(crate) struct Issuing {
    domain: String,
    email: Option<String>,
    staging: bool,
    folder: PathBuf,
    /// What to answer a domain check with, during an order.
    check: RwLock<Option<Arc<CertifiedKey>>>,
    issued: RwLock<Option<Current>>,
}

impl Issuing {
    /// Sets up in `folder`, picking up any certificate for this domain saved
    /// there by an earlier run. Nothing is asked of Let's Encrypt until `run`.
    pub fn new(
        domain: String,
        email: Option<String>,
        staging: bool,
        folder: PathBuf,
    ) -> Result<Self, String> {
        create_private_folder(&folder)
            .map_err(|error| format!("Can't set up {}: {error}", folder.display()))?;
        let issuing = Self {
            domain,
            email,
            staging,
            folder,
            check: RwLock::default(),
            issued: RwLock::default(),
        };
        if issuing.certificate_path().exists() {
            match issuing.read_saved() {
                Ok(saved) => {
                    info!("Using the saved Let's Encrypt certificate");
                    *issuing.issued.write().expect("never poisoned") = Some(saved);
                }
                Err(error) => warn!("Asking for a new certificate: {error}"),
            }
        }
        Ok(issuing)
    }

    /// The answer to a domain check for this name, during an order.
    pub fn check_answer(&self, name: Option<&str>) -> Option<Arc<CertifiedKey>> {
        if name != Some(&self.domain) {
            return None;
        }
        self.check.read().expect("never poisoned").clone()
    }

    /// Does something with the issued certificate, if it can be given out now.
    pub fn with_issued<T>(&self, now: i64, using: impl FnOnce(&Current) -> T) -> Option<T> {
        let issued = self.issued.read().expect("never poisoned");
        issued
            .as_ref()
            .filter(|issued| (issued.not_before..=issued.not_after).contains(&now))
            .map(using)
    }

    /// Runs for as long as the server does: asks for a certificate when one is
    /// due, waiting longer after each failure.
    pub async fn run(self: Arc<Self>) {
        let mut failures = 0;
        loop {
            let now = OffsetDateTime::now_utc().unix_timestamp();
            let dates = self
                .issued
                .read()
                .expect("never poisoned")
                .as_ref()
                .map(|issued| (issued.not_before, issued.not_after));
            let wait = match due_in(dates, now) {
                Duration::ZERO => match self.order().await {
                    Ok(issued) => {
                        failures = 0;
                        info!(
                            "Let's Encrypt gave a new certificate: key fingerprint {}",
                            issued.fingerprint
                        );
                        *self.issued.write().expect("never poisoned") = Some(issued);
                        Duration::ZERO
                    }
                    Err(error) => {
                        failures += 1;
                        let wait = retry_after(failures);
                        warn!(
                            "No certificate from Let's Encrypt, trying again in {} minutes (does {}'s port 443 reach this server's secure port?): {error}",
                            wait.as_secs() / 60,
                            self.domain,
                        );
                        wait
                    }
                },
                due => due.min(CHECK_AT_LEAST_EVERY),
            };
            *self.check.write().expect("never poisoned") = None;
            tokio::time::sleep(wait).await;
        }
    }
}

/// How long until a certificate should be renewed, with a third of its life left
/// (as Let's Encrypt suggests), or straight away if there is none or it is time.
fn due_in(dates: Option<(i64, i64)>, now: i64) -> Duration {
    let Some((not_before, not_after)) = dates else {
        return Duration::ZERO;
    };
    let renew_at = not_after - (not_after - not_before) / 3;
    Duration::from_secs(u64::try_from(renew_at - now).unwrap_or(0))
}

/// How long to wait after this many failures in a row.
fn retry_after(failures: u32) -> Duration {
    FIRST_RETRY
        .saturating_mul(2u32.saturating_pow(failures.saturating_sub(1)))
        .min(LAST_RETRY)
}

#[cfg(test)]
pub(crate) mod tests;
