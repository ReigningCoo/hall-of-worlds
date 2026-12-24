//! The ways to log in to a server that the player is offered: what the server
//! said (`LoginOptions`), less what couldn't work from here.

use shared::protocol::{ClientMessage, Credentials, LoginMethod};

use super::come_back::{Barred, barred};
use super::socket::Target;
use super::{Connecting, ServerConnection};
use crate::common::{LoggingIn, LoginProvider};

/// The choice to show, from what the server offered.
pub(super) fn choosing(connecting: &Connecting, failed: Option<String>) -> LoggingIn {
    let elsewhere = match offers_providers(connecting) {
        true => barred_here(connecting).map(|barred| barred.words()),
        false => None,
    };
    LoggingIn::Choosing {
        providers: providers(connecting),
        guests: connecting.methods.contains(&LoginMethod::Guest),
        elsewhere,
        failed,
    }
}

/// Whether the server has providers, and real logins can go to it: only over
/// a secure connection, which a guest's token needn't have.
pub(super) fn offers_providers(connecting: &Connecting) -> bool {
    let secure = matches!(&connecting.target, Target::Url { url, .. } if url.starts_with("wss://"));
    let mut methods = connecting.methods.iter();
    secure && methods.any(|method| *method != LoginMethod::Guest)
}

/// Why a login on a provider's website couldn't come back here, if so.
fn barred_here(connecting: &Connecting) -> Option<Barred> {
    barred(&connecting.target, connecting.address.as_deref())
}

/// The providers to choose from: none if a login couldn't come back here.
pub(super) fn providers(connecting: &Connecting) -> Vec<LoginProvider> {
    if !offers_providers(connecting) || barred_here(connecting).is_some() {
        return Vec::new();
    }
    let offered = connecting.methods.iter().filter_map(|method| match method {
        LoginMethod::Guest => None,
        LoginMethod::Provider { name, label } => Some(LoginProvider {
            name: name.clone(),
            label: label.clone(),
            invite: None,
        }),
        LoginMethod::Discord { invite } => Some(LoginProvider {
            name: shared::protocol::DISCORD.into(),
            label: "Discord".into(),
            invite: invite.clone(),
        }),
    });
    offered.collect()
}

/// Logs in as a guest. `Err` says why it can't.
pub(super) fn guest(
    connection: &ServerConnection,
    connecting: &mut Connecting,
) -> Result<(), String> {
    if !connecting.methods.contains(&LoginMethod::Guest) {
        return Err("This server needs an account, which can only be logged in to securely".into());
    }
    let token = match connecting.guest {
        Some(token) => token,
        None => super::guest::token(&connecting.target)?,
    };
    connecting.guest = Some(token);
    connection
        .link
        .send(&ClientMessage::Login(Credentials::Guest(token)));
    Ok(())
}
