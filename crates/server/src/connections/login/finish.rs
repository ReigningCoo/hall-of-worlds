//! Finishing logins on providers' websites. The browser takes a receipt to the
//! game on its own device, and that game brings it here (`FinishLogin`): only
//! for the login its own connection began. A login that didn't work on the
//! website is told to the client that began it.

use bevy::prelude::*;
use shared::protocol::{DiscordLink, EmailAddress, LoginReceipt, ServerMessage};

use super::super::{Client, Connections, Phase};
use super::{finish_link, let_in};
use crate::accounts::{AccountId, Accounts, LoginKey};
use crate::oidc::{Finished, Logins, Proved};
use crate::{ServerOptions, ServerWorld, ServerWorlds};

/// Finishes the login or link this client began, with the receipt its
/// player's browser brought: `false` if it should be disconnected.
pub(in super::super) fn finish_login(
    client: &mut Client,
    receipt: LoginReceipt,
    accounts: &mut Accounts,
    world: &ServerWorld,
    options: &ServerOptions,
    logins: Option<&Logins>,
) -> bool {
    if !client.may_try_login() {
        return false;
    }
    let brought = client.login.state.as_deref().zip(logins);
    let found = brought.and_then(|(state, logins)| Some((logins.redeem(&receipt, state)?, logins)));
    let Some((finished, logins)) = found.filter(|(finished, _)| is_for(client, finished.link))
    else {
        let reason = "that login has run out or was already used".into();
        return didnt_work(client, client.phase != Phase::LoggingIn, reason);
    };
    client.login.state = None;
    match finished.link {
        Some(id) => finish_link(client, id, finished.proved, accounts, logins),
        None => let_in_with(client, finished, accounts, world, options, logins),
    }
}

/// Whether a login may be finished for this client now: a link for the client
/// logged in to its account, any other for one still logging in.
fn is_for(client: &Client, link: Option<AccountId>) -> bool {
    match link {
        Some(id) => client.account == Some(id),
        None => client.phase == Phase::LoggingIn,
    }
}

/// Lets the client in to the account of whoever the provider vouched for,
/// with a session to log in with next time.
fn let_in_with(
    client: &mut Client,
    finished: Finished,
    accounts: &mut Accounts,
    world: &ServerWorld,
    options: &ServerOptions,
    logins: &Logins,
) -> bool {
    let proved = finished.proved;
    let (key, shown) = match &proved {
        Proved::Email(email) => (LoginKey::Email(logins.email_key(email)), email.clone()),
        Proved::Discord(user) => (
            LoginKey::Discord(logins.discord_key(user.id)),
            format!("{} on Discord", user.name),
        ),
    };
    let made = accounts.log_in(&key).and_then(|id| {
        if let Proved::Discord(user) = &proved {
            accounts.note_discord(&id, user.id)?;
        }
        Ok((id, accounts.new_session(id)?))
    });
    match made {
        Ok((id, session)) => {
            let email = EmailAddress(shown);
            let how = format!("through {}", finished.provider);
            client
                .link
                .send(&ServerMessage::LoggedIn { session, email })
                && let_in(client, id, how, accounts, world, options, logins)
        }
        Err(error) => client.refuse_for_saves(&error),
    }
}

/// Tells a client why its login (or `link`) didn't work: it may try again.
/// `false` if the client has gone.
fn didnt_work(client: &Client, link: bool, reason: String) -> bool {
    client.link.send(&match link {
        true => ServerMessage::DiscordLink(DiscordLink::Failed(reason)),
        false => ServerMessage::LoginFailed(reason),
    })
}

/// Tells the clients still waiting on logins that didn't work on the
/// provider's website.
pub(crate) fn tell_turned_down(
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
    logins: Option<Res<Logins>>,
) {
    let Some(logins) = logins else {
        return;
    };
    let now = worlds.action_clock().ticks();
    for turned_down in logins.turned_down() {
        let (provider, reason) = (&turned_down.provider, turned_down.reason);
        info!("A login through {provider} didn't work: {reason}");
        let waiting = connections.clients.iter_mut().find(|client| {
            !client.gone
                && is_for(client, turned_down.link)
                && client.login.state.as_deref() == Some(turned_down.state.as_str())
        });
        // It left, or began another.
        let Some(client) = waiting else {
            continue;
        };
        client.login.state = None;
        client.login.heard(now);
        if !didnt_work(client, turned_down.link.is_some(), reason) {
            client.disconnect(worlds.of(client.world));
        }
    }
}

#[cfg(test)]
mod tests;
