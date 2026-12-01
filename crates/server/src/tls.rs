//! The server's certificate: which one to use (`Security`), making and keeping
//! a self-signed one in the data folder, loading the admin's own files and
//! noticing when they are replaced, or one from Let's Encrypt (`lets_encrypt`).
//!
//! A certificate holds the public key and is given to anyone who connects; the
//! private key proves the server owns it and never leaves the server. Clients
//! remember the public key of a self-signed certificate, so a renewed
//! certificate keeps the same key.

// Split into files (`cargo xtask lint` keeps files small). Only reading a
// certificate (`facts`) is needed without the `listen` feature: by clients
// checking a server's.
#[cfg(feature = "listen")]
mod certificates;
mod facts;
#[cfg(feature = "listen")]
mod files;
#[cfg(feature = "listen")]
mod security;

#[cfg(feature = "listen")]
use certificates::modified;
#[cfg(feature = "listen")]
pub(super) use certificates::{Certificates, Current};
#[cfg(feature = "listen")]
use facts::key_fingerprint;
pub use facts::{CertificateFacts, certificate_facts};
#[cfg(feature = "listen")]
use files::generated;
#[cfg(feature = "listen")]
pub(super) use files::{create_private_folder, read_pair, write_private};
#[cfg(feature = "listen")]
pub use security::{CertificateSource, Security};
#[cfg(all(test, feature = "listen"))]
use security::{DEFAULT_TLS_ADDRESS, Settings, is_domain};

#[cfg(feature = "listen")]
use time::Duration;

/// The names a generated certificate always covers (`HOW_TLS_NAMES` adds more).
#[cfg(feature = "listen")]
const LOCAL_NAMES: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

/// How long a generated certificate lasts.
#[cfg(feature = "listen")]
const LASTS: Duration = Duration::days(3650);

/// A generated certificate with less than this left is renewed on starting.
#[cfg(feature = "listen")]
const RENEW_WITHIN: Duration = Duration::days(365);

#[cfg(all(test, feature = "listen"))]
pub(crate) mod tests;
