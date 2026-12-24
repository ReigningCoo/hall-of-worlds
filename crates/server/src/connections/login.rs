//! Logging in: as a guest, with a session token, or on a provider's website
//! (`oidc`), whose logins are finished in `finish`. Account events are logged by the account's id, never by
//! anything a person could be known by.

use bevy::prelude::*;
use shared::protocol::{Credentials, ServerMessage};

use super::Client;
use super::characters::offer_characters;
use crate::accounts::{AccountId, Accounts, LoginKey};
use crate::oidc::{Begun, Logins};
use crate::roles::Held;
use crate::storage::now;
use crate::{ServerOptions, ServerWorld};
use shared::role::{BANNED, Permission};

mod finish;
mod link_discord;
mod member;
mod patience;

pub(super) use finish::finish_login;
pub(crate) use finish::tell_turned_down;
pub(super) use link_discord::link_discord;
use link_discord::{finish_link, tell_discord};
pub(crate) use member::check_discord;
pub(super) use member::{DiscordGate, LINK_FIRST};
use member::{check_linked, let_in};
pub(crate) use patience::LoginUnderWay;

#[cfg(test)]
mod link_discord_tests;
#[cfg(test)]
mod member_tests;

/// Logs in with what the client sent: `false` if it should be disconnected.
pub(super) fn log_in(
    client: &mut Client,
    credentials: Credentials,
    world: &ServerWorld,
    accounts: &mut Accounts,
    options: &ServerOptions,
    logins: Option<&Logins>,
) -> bool {
    let failed = |client: &Client, reason: &str| {
        client.link.send(&ServerMessage::LoginFailed(reason.into()))
    };
    if !client.may_try_login() {
        return false;
    }
    match (credentials, logins) {
        (Credentials::Guest(_), _) if !options.guests => {
            client.link.send(&ServerMessage::Refused(
                "this server doesn't take guests".into(),
            ));
            false
        }
        (Credentials::Guest(token), _) => match accounts.log_in(&LoginKey::Guest(token)) {
            Ok(id) => logged_in(client, id, "as a guest", accounts, world, options),
            Err(error) => client.refuse_for_saves(&error),
        },
        (Credentials::Session(_) | Credentials::Provider { .. }, None) => {
            failed(client, "this server doesn't take account logins just now")
        }
        (Credentials::Session(token), Some(logins)) => match accounts.session(&token) {
            Ok(Some(id)) if logins.discord_only() => match accounts.discord_of(&id) {
                Ok(Some(_)) => let_in(client, id, "again".into(), accounts, world, options, logins),
                Ok(None) => failed(client, "this server only takes Discord logins just now"),
                Err(error) => client.refuse_for_saves(&error),
            },
            Ok(Some(id)) => let_in(client, id, "again".into(), accounts, world, options, logins),
            Ok(None) => failed(client, "this login has run out: log in again"),
            Err(error) => client.refuse_for_saves(&error),
        },
        (Credentials::Provider { name, back }, Some(logins)) => match logins.begin(&name, back) {
            Ok(begun) => open_login(client, begun, logins),
            Err(reason) => failed(client, &reason),
        },
    }
}

/// Sends the client to a provider's page for the login it just began, the only
/// one it can finish now. `false` if the client has gone.
fn open_login(client: &mut Client, begun: Begun, logins: &Logins) -> bool {
    let Begun { state, url } = begun;
    if let Some(old) = client.login.state.replace(state.clone()) {
        logins.forget(&old);
    }
    client.link.send(&ServerMessage::OpenLogin { url, state })
}

/// A client has logged in to an account, and is offered its characters
/// (`offer_characters`). `how` says how, for the log.
pub(super) fn logged_in(
    client: &mut Client,
    id: AccountId,
    how: &str,
    accounts: &mut Accounts,
    world: &ServerWorld,
    options: &ServerOptions,
) -> bool {
    let guest = match accounts.account(&id) {
        Ok(account) => account.guest,
        Err(error) => return client.refuse_for_saves(&error),
    };
    let held = accounts.roles.held(id, guest, now());
    if held.badge.id.is(BANNED) {
        info!("Account {} was turned away: banned", id.0);
        client.link.send(&ServerMessage::Refused(banned(&held)));
        return false;
    }
    if options.lockdown && !held.powers.may(Permission::ServerOptions) {
        info!("Account {} was turned away: locked down", id.0);
        let reason = super::lockdown::LOCKED_DOWN.into();
        client.link.send(&ServerMessage::Refused(reason));
        return false;
    }
    info!("Account {} logged in {how}", id.0);
    client.account = Some(id);
    client.take_role(held, &accounts.roles);
    offer_characters(client, accounts, world, options.difficulties)
}

/// What a banned player is told.
pub(super) fn banned(held: &Held) -> String {
    let until = match held.until {
        Some(until) => format!(" until {}", crate::roles::log_stamp(until)),
        None => String::new(),
    };
    match held.reason.as_str() {
        "" => format!("this account is banned{until}"),
        reason => format!("this account is banned{until}: {reason}"),
    }
}
