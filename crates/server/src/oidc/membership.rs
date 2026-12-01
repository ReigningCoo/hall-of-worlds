//! `Membership`: what Discord said of a user and the server's Discord server.

/// What Discord said of one user and the server's Discord server.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "listen"), allow(dead_code))]
pub(crate) enum Membership {
    /// On it, with these Discord roles (by id).
    Member(Vec<u64>),
    /// Not on it (or no such user).
    NotMember,
    /// Discord couldn't be asked just now (unreachable, failing, or busy past
    /// waiting): players are let in as they are, and asked again later.
    Unknown(String),
    /// Discord refused the bot (a wrong token, or the bot not on that Discord
    /// server): nobody new can be let in until the host puts it right.
    Refused(String),
}
