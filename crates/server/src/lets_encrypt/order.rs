//! Asking Let's Encrypt for a certificate: the account, the order, and the
//! answer to its check of the domain.

use std::sync::Arc;
use std::time::Duration;
use std::{fs, io};

use bevy::log::info;
use instant_acme::{
    Account, AccountCredentials, AuthorizationStatus, ChallengeType, Identifier, NewAccount,
    NewOrder, OrderStatus, RetryPolicy,
};
use rcgen::{CertificateParams, CustomExtension, DistinguishedName, KeyPair};
use rustls::crypto::ring::default_provider;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::sign::CertifiedKey;

use super::Issuing;
use super::files::{is_of, service};
use crate::tls::{Current, write_private};

/// How long Let's Encrypt gets to check the domain and to issue the certificate.
const ORDER_POLICY: RetryPolicy = RetryPolicy::new().timeout(Duration::from_secs(120));

impl Issuing {
    /// The account: saved from an earlier run, or made (and saved) now.
    async fn account(&self) -> Result<Account, String> {
        let path = self.account_path();
        match fs::read_to_string(&path) {
            // One of the other service's (from before each had a folder of its
            // own) is no use here: another is made in its place.
            Ok(text) if !is_of(&text, !self.staging) => {
                let credentials: AccountCredentials =
                    ron::from_str(&text).map_err(|error| error.to_string())?;
                return Account::builder()
                    .map_err(|error| error.to_string())?
                    .from_credentials(credentials)
                    .await
                    .map_err(|error| error.to_string());
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(error.to_string());
            }
            _ => {}
        }
        let contact = self.email.as_ref().map(|email| format!("mailto:{email}"));
        let contact: Vec<&str> = contact.iter().map(String::as_str).collect();
        let directory = service(self.staging);
        info!(
            "Accepting Let's Encrypt's terms, as HOW_LETS_ENCRYPT_DOMAIN asks: {}",
            directory.url()
        );
        let (account, credentials) = Account::builder()
            .map_err(|error| error.to_string())?
            .create(
                &NewAccount {
                    contact: &contact,
                    terms_of_service_agreed: true,
                    only_return_existing: false,
                },
                directory.url().to_owned(),
                None,
            )
            .await
            .map_err(|error| error.to_string())?;
        let text = ron::to_string(&credentials).map_err(|error| error.to_string())?;
        write_private(&path, &text).map_err(|error| error.to_string())?;
        Ok(account)
    }

    /// Asks for a certificate, answers the check, and saves what comes back.
    pub(super) async fn order(&self) -> Result<Current, String> {
        let text = |error: instant_acme::Error| error.to_string();
        let account = self.account().await?;
        let identifiers = [Identifier::Dns(self.domain.clone())];
        let mut order = account
            .new_order(&NewOrder::new(&identifiers))
            .await
            .map_err(text)?;

        let mut authorizations = order.authorizations();
        while let Some(authorization) = authorizations.next().await {
            let mut authorization = authorization.map_err(text)?;
            match authorization.status {
                AuthorizationStatus::Pending => {}
                AuthorizationStatus::Valid => continue,
                status => return Err(format!("the domain's check is {status:?}")),
            }
            let mut challenge = authorization
                .challenge(ChallengeType::TlsAlpn01)
                .ok_or("Let's Encrypt offered no TLS check")?;
            let digest = challenge.key_authorization().digest();
            let answer = check_certificate(&self.domain, digest.as_ref())?;
            *self.check.write().expect("never poisoned") = Some(answer);
            challenge.set_ready().await.map_err(text)?;
        }

        let status = order.poll_ready(&ORDER_POLICY).await.map_err(text)?;
        if status != OrderStatus::Ready {
            let reason = order
                .authorizations()
                .next()
                .await
                .and_then(Result::ok)
                .map(|authorization| format!("{:?}", authorization.status));
            return Err(format!("the order is {status:?} ({reason:?})"));
        }
        let request = certificate_request(&self.domain, &self.key()?)?;
        order.finalize_csr(&request).await.map_err(text)?;
        let chain = order.poll_certificate(&ORDER_POLICY).await.map_err(text)?;
        self.save(&chain)
    }
}

/// What is asked to be signed (a CSR, as DER): a certificate of `key` for `domain`.
pub(super) fn certificate_request(domain: &str, key: &KeyPair) -> Result<Vec<u8>, String> {
    let text = |error: rcgen::Error| error.to_string();
    let mut params = CertificateParams::new(vec![domain.to_owned()]).map_err(text)?;
    // Only the names count: Let's Encrypt wants no title.
    params.distinguished_name = DistinguishedName::new();
    let request = params.serialize_request(key).map_err(text)?;
    Ok(request.der().to_vec())
}

/// The special certificate proving this server is answering for `domain`.
pub(super) fn check_certificate(domain: &str, digest: &[u8]) -> Result<Arc<CertifiedKey>, String> {
    let text = |error: rcgen::Error| error.to_string();
    let key = KeyPair::generate().map_err(text)?;
    let mut params = CertificateParams::new(vec![domain.to_owned()]).map_err(text)?;
    params.custom_extensions = vec![CustomExtension::new_acme_identifier(digest)];
    let certificate = params.self_signed(&key).map_err(text)?;
    let private_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der()));
    let signing_key = default_provider()
        .key_provider
        .load_private_key(private_key)
        .map_err(|error| error.to_string())?;
    let chain = vec![CertificateDer::from(certificate.der().to_vec())];
    Ok(Arc::new(CertifiedKey::new(chain, signing_key)))
}
