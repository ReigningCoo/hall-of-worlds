//! `DiscordUser`: who Discord vouched for.

use std::fmt;

/// A Discord user, as Discord vouched for them: only for this login, never
/// kept but for the id (`AccountSave::discord`) and never logged.
#[derive(Clone, PartialEq, Eq)]
#[cfg_attr(not(feature = "listen"), allow(dead_code))]
pub(crate) struct DiscordUser {
    /// Discord's id for them, which never changes.
    pub id: u64,
    /// Their Discord name, for their own client's menus only.
    pub name: String,
}

/// By hand, so neither reaches a log.
impl fmt::Debug for DiscordUser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DiscordUser(hidden)")
    }
}
