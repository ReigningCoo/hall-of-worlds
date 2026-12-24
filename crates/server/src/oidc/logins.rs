//! `Logins`: the providers this server logs players in with, and the logins
//! under way (only with the `listen` feature).

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use axum::Router;
use axum::extract::RawQuery;
use axum::routing::get;
use bevy::prelude::*;
use shared::protocol::{ComeBack, LoginMethod, LoginReceipt};

use super::http::Http;
use super::members::Members;
use super::pending::{Pending, Waiting};
use super::provider::{Kind, Provider};
use super::receipts::Receipts;
use super::{Begun, CALLBACK_PATH, Finished, LoginSecret, Membership, Setup, TurnedDown, callback};
use crate::accounts::{AccountId, DiscordKey, EmailKey};

/// The providers this server logs players in with, and the logins under way.
/// Shared by the game and the network thread.
#[derive(Resource, Clone)]
pub struct Logins(pub(super) Arc<Inner>);

pub(super) struct Inner {
    pub(super) providers: Vec<Provider>,
    /// Where providers send players back to (`CALLBACK_PATH` on the server's
    /// public address).
    pub(super) callback: String,
    secret: LoginSecret,
    /// Whether Discord is the only way in (`HOW_DISCORD_ONLY`).
    discord_only: bool,
    pub(super) http: Http,
    /// The bot checking membership of the server's Discord server, when
    /// required (`HOW_DISCORD_SERVER_ID`).
    members: Option<Members>,
    pending: Mutex<Pending>,
    receipts: Mutex<Receipts>,
    turned_down: (Mutex<Sender<TurnedDown>>, Mutex<Receiver<TurnedDown>>),
}

impl Logins {
    /// Reads each OIDC provider's discovery document, leaving out (with a
    /// warning) those that can't be read, and adds Discord: `None` if that
    /// leaves none. `from_environment` (in `setup.rs`) reads the settings.
    pub(crate) fn start(setup: Setup, callback: String, secret: LoginSecret) -> Option<Self> {
        let http = Http::new()
            .inspect_err(|error| warn!("{error}: logins through providers are off"))
            .ok()?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a tokio runtime");
        let mut providers: Vec<Provider> = runtime.block_on(async {
            let mut ready = Vec::new();
            for settings in setup.oidc {
                let name = settings.name.clone();
                match Provider::discover(&http, settings).await {
                    Ok(provider) => ready.push(provider),
                    Err(error) => warn!("Can't use {name} for logging in: {error}"),
                }
            }
            ready
        });
        let site = setup.discord.as_ref().map(|discord| discord.site.clone());
        providers.extend(setup.discord.map(Provider::discord));
        let members = match (setup.member, site) {
            (Some(member), Some(site)) => Some(Members::start(http.clone(), site, member)),
            _ => None,
        };
        if providers.is_empty() {
            return None;
        }
        let names: Vec<&str> = providers.iter().map(|p| p.name.as_str()).collect();
        info!(
            "Logging in through {}, back at {callback}",
            names.join(", ")
        );
        let (sender, receiver) = mpsc::channel();
        Some(Self(Arc::new(Inner {
            providers,
            callback,
            secret,
            discord_only: setup.discord_only,
            http,
            members,
            pending: Mutex::default(),
            receipts: Mutex::default(),
            turned_down: (Mutex::new(sender), Mutex::new(receiver)),
        })))
    }

    /// Whether Discord is the only way in (`HOW_DISCORD_ONLY`): no other
    /// provider and no guests, and sessions only for Discord's accounts.
    pub fn discord_only(&self) -> bool {
        self.0.discord_only
    }

    /// Whether players must be on the server's Discord server
    /// (`HOW_DISCORD_SERVER_ID`), checked by its bot.
    pub fn requires_member(&self) -> bool {
        self.0.members.is_some()
    }

    /// Asks the bot whether this Discord user is on the server's Discord
    /// server: answered by a later `member_answers`. Nothing if not required.
    pub(crate) fn ask_member(&self, user: u64) {
        if let Some(members) = &self.0.members {
            members.ask(user);
        }
    }

    /// The bot's answers since last asked, by Discord user id.
    pub(crate) fn member_answers(&self) -> Vec<(u64, Membership)> {
        self.0
            .members
            .as_ref()
            .map(Members::answers)
            .unwrap_or_default()
    }

    /// The ways to log in this offers, for `LoginOptions`.
    pub(crate) fn methods(&self) -> Vec<LoginMethod> {
        let providers = self.0.providers.iter();
        providers
            .map(|provider| match &provider.kind {
                Kind::Oidc => LoginMethod::Provider {
                    name: provider.name.clone(),
                    label: provider.label.clone(),
                },
                Kind::Discord { invite } => LoginMethod::Discord {
                    invite: invite.clone(),
                },
            })
            .collect()
    }

    /// The address providers send players back to, for `LoginOptions`.
    pub(crate) fn address(&self) -> &str {
        let callback = &self.0.callback;
        callback.strip_suffix(CALLBACK_PATH).unwrap_or(callback)
    }

    /// Starts logging in with the provider of this name, for a game its
    /// player's browser reaches by `back`. An error says why it can't.
    pub(crate) fn begin(&self, name: &str, back: ComeBack) -> Result<Begun, String> {
        let found = self.0.providers.iter().position(|p| p.name == name);
        let index = found.ok_or_else(|| format!("this server doesn't log in with {name:?}"))?;
        self.begin_at(index, None, back)
    }

    /// Whether this server logs in with Discord.
    pub(crate) fn has_discord(&self) -> bool {
        self.discord().is_some()
    }

    /// Where Discord is in the list of providers, if it is there.
    fn discord(&self) -> Option<usize> {
        let mut providers = self.0.providers.iter();
        providers.position(|provider| matches!(provider.kind, Kind::Discord { .. }))
    }

    /// Starts linking Discord to this account (logged in to another way): as
    /// `begin`, but it finishes with `Finished::link` set, used only once.
    pub(crate) fn begin_link(&self, account: AccountId, back: ComeBack) -> Result<Begun, String> {
        let index = self
            .discord()
            .ok_or("this server doesn't log in with Discord")?;
        self.begin_at(index, Some(account), back)
    }

    fn begin_at(
        &self,
        index: usize,
        link: Option<AccountId>,
        back: ComeBack,
    ) -> Result<Begun, String> {
        let mut pending = self.0.pending.lock().expect("never poisoned");
        let (state, challenge) = pending.begin(index, link, back)?;
        let url = self.0.providers[index].login_page(&self.0.callback, &state, &challenge);
        Ok(Begun { state, url })
    }

    /// Forgets a login its player gave up on, so it can't be finished.
    pub(crate) fn forget(&self, state: &str) {
        self.0.pending.lock().expect("never poisoned").forget(state);
        self.receipts().forget(state);
    }

    pub(super) fn take(&self, state: &str) -> Option<Waiting> {
        self.0.pending.lock().expect("never poisoned").take(state)
    }

    fn receipts(&self) -> MutexGuard<'_, Receipts> {
        self.0.receipts.lock().expect("never poisoned")
    }

    /// Keeps a login a provider said yes to for the game that began it, which
    /// needs the receipt to finish it (`redeem`).
    pub(super) fn keep(&self, finished: Finished) -> Result<LoginReceipt, String> {
        self.receipts().keep(finished, Instant::now())
    }

    /// The login this receipt was given for, if it was begun with `state` and
    /// the receipt hasn't run out or been used.
    pub(crate) fn redeem(&self, receipt: &LoginReceipt, state: &str) -> Option<Finished> {
        self.receipts().take(receipt, state, Instant::now())
    }

    pub(super) fn turn_down(&self, turned_down: TurnedDown) {
        let sender = self.0.turned_down.0.lock().expect("never poisoned");
        // The receiver lives as long as this.
        let _ = sender.send(turned_down);
    }

    /// The logins that didn't work on the provider's website since last asked.
    pub(crate) fn turned_down(&self) -> Vec<TurnedDown> {
        let receiver = self.0.turned_down.1.lock().expect("never poisoned");
        receiver.try_iter().collect()
    }

    /// The key an email address is known by (`LoginSecret::email_key`).
    pub(crate) fn email_key(&self, email: &str) -> EmailKey {
        self.0.secret.email_key(email)
    }

    /// The key a Discord user id is known by (`LoginSecret::discord_key`).
    pub(crate) fn discord_key(&self, user: u64) -> DiscordKey {
        self.0.secret.discord_key(user)
    }

    /// The page providers send players back to.
    pub(crate) fn routes(&self) -> Router {
        let logins = self.clone();
        Router::new().route(
            CALLBACK_PATH,
            get(move |query: RawQuery| callback::came_back(logins.clone(), query)),
        )
    }
}
