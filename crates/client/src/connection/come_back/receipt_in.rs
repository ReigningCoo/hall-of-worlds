//! The receipt in an address a login's browser went to: only one with the
//! login's own state counts.

use shared::protocol::LoginReceipt;

/// The receipt in an address's query (what follows its `?`), if it has this
/// `state` too. Both are plain letters and digits, so nothing needs decoding.
pub(super) fn receipt_in(query: &str, state: &str) -> Option<LoginReceipt> {
    let value = |name: &str| {
        let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
        pairs.find(|(key, _)| *key == name).map(|(_, value)| value)
    };
    if value("state")? != state {
        return None;
    }
    LoginReceipt::from_hex(value("receipt")?)
}

/// The receipt in an address that opened a phone's app
/// (`shared::protocol::APP_SCHEME`), if it is for the login with this `state`.
#[cfg(any(test, mobile))]
pub(super) fn receipt_in_app_address(address: &str, state: &str) -> Option<LoginReceipt> {
    let rest = address.strip_prefix(shared::protocol::APP_SCHEME)?;
    let query = rest.strip_prefix("://login?")?;
    // A browser may carry over what followed a `#` on the page before.
    receipt_in(query.split('#').next()?, state)
}

#[cfg(test)]
mod tests;
