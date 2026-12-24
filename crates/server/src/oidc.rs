//! Logging in through providers' websites (OIDC), such as Google, and Discord
//! (OAuth2, `discord.rs`). See "Logging in through a provider" in
//! `docs/context/server/server.md`.
//!
//! A client asks to log in with a provider (`Credentials::Provider`) and is sent
//! the provider's page to open in the player's browser. The provider sends the
//! browser back to this server (`CALLBACK_PATH`, on the network thread), which
//! swaps the code for the email address the provider has verified (or the
//! Discord user id), keeps it for a minute under a receipt (`receipts`), and
//! sends the browser on to the game on the same device (`ComeBack`) with it.
//! That game finishes the login with the receipt (`redeem`), on the connection
//! that began it. Only a key made from the address or id with the login secret
//! is kept (`LoginSecret`), and the account found by it.
//!
//! Without the `listen` feature there is no port to come back to, so `Logins`
//! is a stand-in that can never be made (`off.rs`), and the game's login code
//! stays as it is.

use crate::accounts::AccountId;

// Split into files (`cargo xtask lint` keeps files small).
#[cfg(feature = "listen")]
mod callback;
#[cfg(feature = "listen")]
mod config;
#[cfg(feature = "listen")]
mod discord;
#[cfg(feature = "listen")]
mod http;
#[cfg(feature = "listen")]
mod logins;
#[cfg(feature = "listen")]
mod member;
#[cfg(feature = "listen")]
mod members;
mod membership;
#[cfg(not(feature = "listen"))]
mod off;
#[cfg(feature = "listen")]
mod pending;
#[cfg(feature = "listen")]
mod provider;
#[cfg(feature = "listen")]
mod receipts;
#[cfg(feature = "listen")]
mod secret;
#[cfg(feature = "listen")]
mod setup;
mod user;

#[cfg(feature = "listen")]
pub use logins::Logins;
pub(crate) use membership::Membership;
#[cfg(not(feature = "listen"))]
pub use off::Logins;
#[cfg(feature = "listen")]
pub(crate) use secret::LoginSecret;
#[cfg(feature = "listen")]
pub(crate) use setup::Setup;
pub(crate) use user::DiscordUser;

/// Where providers send players back to.
#[cfg(feature = "listen")]
pub const CALLBACK_PATH: &str = "/login/callback";

/// A login just begun (`Logins::begin`, `begin_link`).
#[cfg_attr(not(feature = "listen"), allow(dead_code))]
pub(crate) struct Begun {
    /// What it is known by until it is finished: only its own connection is
    /// told it, and only that one can finish it.
    pub state: String,
    /// The provider's page to send the player to.
    pub url: String,
}

/// A login a provider said yes to, for the game that began it to finish.
#[cfg_attr(not(feature = "listen"), allow(dead_code))]
pub(crate) struct Finished {
    /// The state it was begun with (`Logins::begin`).
    pub state: String,
    /// Which provider.
    pub provider: String,
    /// The account it links to, if it links rather than logs in
    /// (`begin_link`): only for the client logged in to it.
    pub link: Option<AccountId>,
    /// Who the provider vouched for.
    pub proved: Proved,
}

/// A login that didn't work on the provider's website.
#[cfg_attr(not(feature = "listen"), allow(dead_code))]
pub(crate) struct TurnedDown {
    /// As `Finished`'s.
    pub state: String,
    pub provider: String,
    pub link: Option<AccountId>,
    /// Why, for the player.
    pub reason: String,
}

/// Who a provider vouched for.
#[cfg_attr(not(feature = "listen"), allow(dead_code))]
pub(crate) enum Proved {
    /// An OIDC provider: the email address (never kept or logged).
    Email(String),
    /// Discord: the user.
    Discord(DiscordUser),
}

/// By hand, so an address never reaches a log.
impl std::fmt::Debug for Proved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Email(_) => f.write_str("Proved::Email(hidden)"),
            Self::Discord(user) => write!(f, "Proved::Discord({user:?})"),
        }
    }
}

#[cfg(all(test, feature = "listen"))]
mod discord_tests;
#[cfg(all(test, feature = "listen"))]
mod member_tests;
#[cfg(all(test, feature = "listen"))]
pub(crate) mod tests;
