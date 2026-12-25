//! Logging in: with the account kept for this server, on a provider's page in
//! the player's browser, or as a guest.
//! `receive` hands the server's login messages on as `FromServer`, answered by
//! `answer_login`; what the player chooses on `login`'s screen comes as
//! `LoginChoice` (`choose_login`), Link Discord's too (its answers are
//! `discord_link.rs`'). A login in the browser comes back by `come_back`, and
//! which ways are offered is `login_ways`'. Characters are `characters`' to answer.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, Credentials, DiscordLink, LoginMethod, ServerMessage};

use super::come_back::{ComingBack, barred};
use super::login_ways::{choosing, guest, offers_providers, providers};
use super::saved_login::{self, SavedLogin};
use super::socket::Target;
use super::{Connecting, FromServer, ServerConnection, give_up};
use crate::common::{
    AccountDiscord, AccountEmail, LoggingIn, LoginChoice, ServerStatus, Session, open_login_page,
};

/// Answers the server's login messages.
#[allow(clippy::too_many_arguments)]
pub(super) fn answer_login(
    mut commands: Commands,
    mut from_server: MessageReader<FromServer>,
    connection: Res<ServerConnection>,
    mut connecting: ResMut<Connecting>,
    mut status: ResMut<ServerStatus>,
    mut logging_in: ResMut<LoggingIn>,
    mut coming: ResMut<ComingBack>,
    mut email: ResMut<AccountEmail>,
) {
    for FromServer(message) in from_server.read() {
        let done = match message {
            ServerMessage::LoginOptions { methods, address } => {
                connecting.methods = methods.clone();
                connecting.address = address.clone();
                log_in(&connection, &mut connecting, &mut logging_in)
            }
            // Given up on before the page's address came, or never asked for.
            ServerMessage::OpenLogin { state, .. } if !coming.expect(state) => Ok(()),
            ServerMessage::OpenLogin { url, .. } => {
                if let Err(reason) = open_login_page(url) {
                    warn!("Can't open the login page: {reason}");
                }
                if let LoggingIn::InBrowser { url: shown, .. } = &mut *logging_in {
                    *shown = Some(url.clone());
                }
                Ok(())
            }
            ServerMessage::LoggedIn {
                session,
                email: told,
            } => {
                let login = SavedLogin {
                    session: *session,
                    email: told.0.trim().to_owned(),
                };
                saved_login::keep(&connecting.target, &login);
                email.0 = Some(login.email);
                connecting.as_guest = false;
                *logging_in = LoggingIn::Not;
                Ok(())
            }
            ServerMessage::LoginFailed(reason) => {
                // A kept session that no longer works is forgotten.
                if std::mem::take(&mut connecting.tried_session) {
                    saved_login::forget(&connecting.target);
                    email.0 = None;
                }
                connecting.as_guest = false;
                coming.stop();
                *logging_in = choosing(&connecting, Some(reason.clone()));
                Ok(())
            }
            ServerMessage::DiscordLink(DiscordLink::Linked | DiscordLink::Failed(_)) => {
                coming.stop();
                Ok(())
            }
            _ => Ok(()),
        };
        if let Err(reason) = done {
            give_up(&mut commands, &mut status, reason);
            return;
        }
    }
}

/// Logs in once `LoginOptions` has come: with the account kept for this
/// server, else by asking the player if it has providers (unless they went in
/// as a guest and only lost the connection), else as a guest.
fn log_in(
    connection: &ServerConnection,
    connecting: &mut Connecting,
    logging_in: &mut LoggingIn,
) -> Result<(), String> {
    connecting.tried_session = false;
    if !offers_providers(connecting) {
        return guest(connection, connecting);
    }
    if let Some(saved) = saved_login::saved(&connecting.target) {
        connecting.tried_session = true;
        let credentials = Credentials::Session(saved.session);
        connection.link.send(&ClientMessage::Login(credentials));
        return Ok(());
    }
    if connecting.as_guest && connecting.methods.contains(&LoginMethod::Guest) {
        return guest(connection, connecting);
    }
    *logging_in = choosing(connecting, None);
    Ok(())
}

/// Acts on what the player chose on the login screen or the menu's Logout.
#[allow(clippy::too_many_arguments)]
pub(super) fn choose_login(
    mut commands: Commands,
    mut choices: MessageReader<LoginChoice>,
    connection: Option<Res<ServerConnection>>,
    mut connecting: ResMut<Connecting>,
    mut status: ResMut<ServerStatus>,
    mut logging_in: ResMut<LoggingIn>,
    mut session: ResMut<Session>,
    mut email: ResMut<AccountEmail>,
    (mut coming, mut discord): (ResMut<ComingBack>, ResMut<AccountDiscord>),
    chosen: Res<crate::common::ChosenServer>,
    mut play_for: ResMut<crate::common::PlayFor>,
) {
    for choice in choices.read() {
        match (choice, &connection) {
            // At the startup menu: forget the account kept for this
            // computer's own server (a browser's page's server).
            (LoginChoice::LogOut, _) => {
                saved_login::forget(&at_start(&chosen, &connecting));
                email.0 = None;
            }
            (LoginChoice::ForgetServer(address), _) => {
                if let Some(address) = shared::protocol::ServerAddress::parse(address) {
                    saved_login::forget(&Target::of_url(address.url()));
                }
            }
            // Connects again (`connect`, at once), and with no account kept
            // the server's login choice is shown, then Character Select.
            (LoginChoice::ChangeUser, Some(_)) => {
                saved_login::forget(&connecting.target);
                email.0 = None;
                info!("Changing user: logging in again");
                super::hang_up(&mut commands);
                // Nothing is sent until the next welcome, though the last
                // map may still be up behind the login choice.
                *status = ServerStatus::Connecting;
                connecting.leave();
                connecting.retry = None;
                // The new account's characters to choose from.
                play_for.set_if_neq(crate::common::PlayFor::Choose);
            }
            (LoginChoice::Cancel, _) => {
                coming.stop();
                *logging_in = LoggingIn::Not;
                *session = Session::AtStart;
            }
            (_, None) => {}
            (LoginChoice::Provider(name), Some(connection)) => {
                let providers = providers(&connecting);
                let Some(provider) = providers.into_iter().find(|p| p.name == *name) else {
                    continue;
                };
                *logging_in = match coming.begin() {
                    Ok(back) => {
                        let name = name.clone();
                        let credentials = Credentials::Provider { name, back };
                        connection.link.send(&ClientMessage::Login(credentials));
                        let url = None;
                        LoggingIn::InBrowser { provider, url }
                    }
                    Err(reason) => choosing(&connecting, Some(reason)),
                };
            }
            (LoginChoice::LinkDiscord, Some(connection)) => {
                let begun = match barred(&connecting.target, connecting.address.as_deref()) {
                    Some(barred) => Err(barred.link_words()),
                    None => coming.begin(),
                };
                match begun {
                    Ok(back) => {
                        connection.link.send(&ClientMessage::LinkDiscord { back });
                    }
                    Err(reason) => discord.0 = Some(DiscordLink::Failed(reason)),
                }
            }
            (LoginChoice::Guest, Some(connection)) => {
                coming.stop();
                *logging_in = LoggingIn::Not;
                connecting.as_guest = true;
                if let Err(reason) = guest(connection, &mut connecting) {
                    give_up(&mut commands, &mut status, reason);
                }
            }
            (LoginChoice::Back, Some(_)) => {
                coming.stop();
                *logging_in = choosing(&connecting, None);
            }
        }
    }
}

/// The account kept for the server Play goes to (or is playing on), for the
/// menus to show: worked out again when that may have changed.
pub(super) fn show_account(
    chosen: Res<crate::common::ChosenServer>,
    connecting: Res<Connecting>,
    session: Res<Session>,
    mut email: ResMut<AccountEmail>,
) {
    if !chosen.is_changed() && !session.is_changed() {
        return;
    }
    let target = if session.is_playing() {
        connecting.target.clone()
    } else {
        at_start(&chosen, &connecting)
    };
    let kept = saved_login::saved(&target).map(|login| login.email);
    email.set_if_neq(AccountEmail(kept));
}

/// Where Play would connect.
fn at_start(chosen: &crate::common::ChosenServer, connecting: &Connecting) -> Target {
    Target::choose(chosen, connecting.environment)
}
