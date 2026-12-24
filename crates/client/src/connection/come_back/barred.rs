//! Whether a login on a provider's website could come back to this game at all.
//! A browser gives the receipt only to pages from the address the server sends
//! players back to, so a page can only log in to the server it came from, open
//! at that address.

use super::super::socket::Target;

/// Why providers aren't offered here, for the player.
// Each only comes up on its own kind of device.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::connection) enum Barred {
    /// This page isn't from the server's login address, which is this if it
    /// is known.
    Elsewhere(Option<String>),
    /// The phone apps can't yet.
    Phone,
}

impl Barred {
    /// For the login screen: a sentence.
    pub(in crate::connection) fn words(&self) -> String {
        match self {
            Self::Elsewhere(Some(address)) => {
                format!("To log in with an account, open {address} in your browser.")
            }
            Self::Elsewhere(None) => {
                "To log in with an account, open this server's own page in your browser.".into()
            }
            Self::Phone => "Logging in with an account isn't possible in this app yet.".into(),
        }
    }

    /// Why Discord can't be linked here, to follow "didn't work: ".
    pub(in crate::connection) fn link_words(&self) -> String {
        match self {
            Self::Elsewhere(Some(address)) => {
                format!("it can only be linked at {address} in your browser")
            }
            Self::Elsewhere(None) => {
                "it can only be linked on this server's own page in your browser".into()
            }
            Self::Phone => "it isn't possible in this app yet".into(),
        }
    }
}

/// Why a login to `target` couldn't come back here, if it couldn't; `address`
/// is where the server says players are sent back to.
#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub(in crate::connection) fn barred(target: &Target, address: Option<&str>) -> Option<Barred> {
    #[cfg(desktop)]
    return None;
    #[cfg(mobile)]
    return Some(Barred::Phone);
    #[cfg(target_arch = "wasm32")]
    {
        let origin = web_sys::window()?.location().origin().ok()?;
        let Target::Url { url } = target;
        page_barred(&origin, url, address)
    }
}

/// As `barred`, for a page from `origin` playing on the server at `socket`.
#[cfg(any(test, target_arch = "wasm32"))]
fn page_barred(origin: &str, socket: &str, address: Option<&str>) -> Option<Barred> {
    let page = host(origin, "https://");
    let server = host(socket, "wss://");
    let login = address.and_then(|address| host(address, "https://"));
    if page.is_some() && page == server && page == login {
        return None;
    }
    // Only a host is shown, whatever the server said.
    let login = login.map(|host| format!("https://{host}/web/"));
    Some(Barred::Elsewhere(login))
}

/// The host (and port, unless it is the usual one) of an address with this
/// scheme; none if it has another, or anything odd in it.
#[cfg(any(test, target_arch = "wasm32"))]
fn host(address: &str, scheme: &str) -> Option<String> {
    let host = address.strip_prefix(scheme)?.split('/').next()?;
    let host = host.strip_suffix(":443").unwrap_or(host);
    let good = |c: char| c.is_ascii_alphanumeric() || "-.:[]".contains(c);
    (!host.is_empty() && host.chars().all(good)).then(|| host.to_ascii_lowercase())
}

#[cfg(test)]
mod tests;
