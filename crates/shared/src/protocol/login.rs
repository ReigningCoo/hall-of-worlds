//! Logging in and choosing a character: what happens between `Hello` and
//! `Welcome`. See "Accounts" in `docs/context/design/server.md`.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::creature::CreatureKind;
use crate::difficulty::Difficulty;
use crate::gender::Gender;
use crate::id::Id;
use crate::sheet::{Appearance, Build};

/// A way of logging in that a server offers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoginMethod {
    /// No login: a token the client makes and keeps, for one character.
    Guest,
    /// Logging in on a provider's website (OIDC), started with
    /// `Credentials::Provider` naming it. `label` is what to call it, such as
    /// "Google".
    Provider { name: String, label: String },
    /// Logging in on Discord's website (plain OAuth2), started with
    /// `Credentials::Provider` naming it `DISCORD`. `invite` is the server's
    /// invitation to its Discord server, for a "Join our Discord" button.
    Discord { invite: Option<String> },
}

/// What `Credentials::Provider` names Discord by (`LoginMethod::Discord`).
pub const DISCORD: &str = "discord";

/// Discord and the account logged in to, told after logging in while the server
/// logs in with Discord (never to a guest), and after a `ClientMessage::LinkDiscord`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiscordLink {
    /// Not linked: Link Discord is offered.
    CanLink,
    /// Not linked, and the server is only for its Discord server's members
    /// (`HOW_DISCORD_SERVER_ID`): it must be linked before playing, so Link
    /// Discord is offered and choosing or making a character isn't.
    MustLink,
    /// Discord leads to this account (logged in with or linked).
    Linked,
    /// Linking didn't work, and why (such as that Discord account having its own).
    Failed(String),
}

/// What a client logs in with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Credentials {
    Guest(GuestToken),
    /// The token a server gave in `LoggedIn`, to log in again without the
    /// provider's website until it runs out.
    Session(SessionToken),
    /// On the website of the provider of this name (`LoginMethod::Provider`):
    /// answered with `OpenLogin`. Once done there, the browser takes a
    /// `LoginReceipt` to the game the way `back` says, and the game's
    /// `ClientMessage::FinishLogin` is answered with `LoggedIn` and
    /// `Characters`; or `LoginFailed` comes at any point.
    Provider {
        name: String,
        back: ComeBack,
    },
}

/// How a browser that has finished on a provider's website reaches the game
/// that began the login, always on the browser's own device. Never an address:
/// the server only ever sends a receipt to one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComeBack {
    /// The game listens on this port of `127.0.0.1` (desktops).
    Loopback { port: u16 },
    /// The game is a page from the same address as the server's: the receipt
    /// waits in the browser's local storage, under `receipt_key`.
    Page,
    /// The game is an app the device opens for `APP_SCHEME` addresses (phones).
    App,
}

/// The scheme of the addresses that open the phone apps (`ComeBack::App`).
pub const APP_SCHEME: &str = "hallofworlds";

/// Where a login's receipt waits in a browser's local storage
/// (`ComeBack::Page`), by the login's state (`ServerMessage::OpenLogin`).
pub fn receipt_key(state: &str) -> String {
    format!("hall-of-worlds-receipt {state}")
}

/// What the server gives a browser that has logged in on a provider's
/// website, for the game on the same device to finish that login with
/// (`ClientMessage::FinishLogin`): once, soon after, and only on the
/// connection that began it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LoginReceipt(pub [u8; 32]);

impl LoginReceipt {
    /// As text, for an address or the browser's storage.
    pub fn to_hex(&self) -> String {
        to_hex(&self.0)
    }

    /// The receipt `to_hex` wrote, if this is one.
    pub fn from_hex(text: &str) -> Option<Self> {
        from_hex(text).map(Self)
    }
}

/// By hand, so a receipt never reaches a log.
impl fmt::Debug for LoginReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LoginReceipt(hidden)")
    }
}

/// A guest's secret: anyone holding it plays that guest. A client keeps one per
/// server, so a server can't use it on another, and servers only store a hash.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestToken(pub [u8; 32]);

impl GuestToken {
    /// As text, for keeping in the client's own data.
    pub fn to_hex(&self) -> String {
        to_hex(&self.0)
    }

    /// The token `to_hex` wrote, if this is one.
    pub fn from_hex(text: &str) -> Option<Self> {
        from_hex(text).map(Self)
    }
}

/// By hand, so a token never reaches a log.
impl fmt::Debug for GuestToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GuestToken(hidden)")
    }
}

/// A secret the server gives on logging in through a provider, standing for
/// that login until it goes unused for a while. The client keeps it per server,
/// and the server only stores a hash.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionToken(pub [u8; 32]);

impl SessionToken {
    /// As text, for keeping in the client's own data.
    pub fn to_hex(&self) -> String {
        to_hex(&self.0)
    }

    /// The token `to_hex` wrote, if this is one.
    pub fn from_hex(text: &str) -> Option<Self> {
        from_hex(text).map(Self)
    }
}

/// By hand, so a token never reaches a log.
impl fmt::Debug for SessionToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SessionToken(hidden)")
    }
}

/// The email address a provider vouched for, sent only to its own player for
/// showing in the menus; for a Discord login, the Discord name instead
/// ("name on Discord"), as Discord isn't asked for an address. The server
/// never keeps either.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailAddress(pub String);

/// By hand, so an address never reaches a log.
impl fmt::Debug for EmailAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EmailAddress(hidden)")
    }
}

fn to_hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.is_ascii() {
        return None;
    }
    let mut bytes = [0; 32];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(bytes)
}

/// Which character. Made by the server, and also the name of their file, which
/// being a UUID keeps safe. One arriving from a client is only used after it is
/// found among the account's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CharacterId(pub Id);

/// What a client asks a new character to be (`ClientMessage::CreateCharacter`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NewCharacter {
    pub name: String,
    /// What they are: refused unless it is `CreatureDef::playable`.
    pub kind: CreatureKind,
    /// Their gender, whose bonus the server adds to the attributes it works out.
    pub gender: Gender,
    /// How they look: refused unless it suits the kind.
    pub appearance: Appearance,
    /// Their triangles: refused unless valid. The server works out the
    /// attributes from them.
    pub build: Build,
    /// How hard the game is for them: the server's nearest allowed one if it
    /// isn't allowed. The only time Ironman can be chosen.
    pub difficulty: Difficulty,
}

#[cfg(test)]
mod tests;
