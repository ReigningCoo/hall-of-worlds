//! Web: guest tokens in the browser's local storage, one for each server.

use bevy::prelude::*;
use shared::protocol::GuestToken;

use super::super::saved_login;
use super::super::socket::Target;
use super::web_key;
use crate::common::Preferences;

/// Set once servers joined before each had a token of its own have been given
/// theirs (`keep_for_known_servers`).
const SPLIT: &str = "hall-of-worlds-guest-tokens-split";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn kept(storage: &web_sys::Storage, key: &str) -> Option<GuestToken> {
    GuestToken::from_hex(&storage.get_item(key).ok().flatten()?)
}

/// The URL of the page's own server's socket.
fn home() -> String {
    let location = web_sys::window().expect("a window").location();
    web_key::home_url(
        &location.protocol().unwrap_or_default(),
        &location.host().unwrap_or_default(),
    )
}

/// This client's token for `target`, made now if it has none. An error if a
/// safe one can't be made.
pub(in crate::connection) fn token(target: &Target) -> Result<GuestToken, String> {
    let Target::Url { url } = target;
    let key = web_key::key(url, &home());
    let storage = storage();
    if let Some(token) = storage.as_ref().and_then(|storage| kept(storage, &key)) {
        return Ok(token);
    }
    let mut bytes = [0; 32];
    web_sys::window()
        .ok_or("no window")?
        .crypto()
        .and_then(|crypto| crypto.get_random_values_with_u8_array(&mut bytes))
        .map_err(|_| "This browser can't provide secure random numbers".to_owned())?;
    let token = GuestToken(bytes);
    if let Some(storage) = storage {
        let _ = storage.set_item(&key, &token.to_hex());
    }
    Ok(token)
}

/// Once, at start: servers in Connect's list from when there was one token for
/// all keep that one, so their guests stay who they are there. Not those played
/// on with an account, which were never given it.
pub(in crate::connection) fn keep_for_known_servers(preferences: Res<Preferences>) {
    let Some(storage) = storage() else {
        return;
    };
    if storage.get_item(SPLIT).ok().flatten().is_some() {
        return;
    }
    if let Some(token) = kept(&storage, web_key::HOME) {
        for address in (preferences.servers.iter()).filter_map(|server| server.parsed()) {
            let target = Target::of_url(address.url());
            let key = web_key::key(&address.url(), &home());
            if saved_login::saved(&target).is_none() && kept(&storage, &key).is_none() {
                let _ = storage.set_item(&key, &token.to_hex());
            }
        }
    }
    let _ = storage.set_item(SPLIT, "1");
}
