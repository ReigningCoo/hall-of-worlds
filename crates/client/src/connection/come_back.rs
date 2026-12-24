//! How a login finished in the player's browser comes back to this game: with
//! a receipt (`shared::protocol::LoginReceipt`) that only reaches the device
//! the browser is on, for the game to finish the login with (`FinishLogin`).
//!
//! - Desktops: the game listens on a port of `127.0.0.1` (`loopback`), only
//!   while a login is under way.
//! - Browsers: the server's page keeps it in local storage (`page`), so the
//!   game's page must come from the address players are sent back to
//!   (`barred`).
//! - Phones: the server's page opens the app's own address (`phone`).

use bevy::prelude::*;
use shared::protocol::{ClientMessage, ComeBack};

use super::ServerConnection;

mod barred;
#[cfg(desktop)]
mod loopback;
#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(mobile)]
mod phone;
#[cfg(not(target_arch = "wasm32"))]
mod receipt_in;

pub(super) use barred::{Barred, barred};
#[cfg(desktop)]
use loopback::Way;
#[cfg(target_arch = "wasm32")]
use page::Way;
#[cfg(mobile)]
use phone::Way;

/// The login (or Discord link) under way in the player's browser, if any:
/// dropping it stops waiting for it.
#[derive(Resource, Default)]
pub(super) struct ComingBack(Option<Way>);

impl ComingBack {
    /// Gets ready for a new login, in place of any other: how the server is
    /// to send it back. An error says why it can't.
    pub(super) fn begin(&mut self) -> Result<ComeBack, String> {
        self.0 = None;
        let (way, back) = Way::open()?;
        self.0 = Some(way);
        Ok(back)
    }

    /// The server gave the login this state: only a receipt with it is taken.
    /// `false` if no login is wanted any more.
    pub(super) fn expect(&mut self, state: &str) -> bool {
        let Some(way) = &mut self.0 else {
            return false;
        };
        way.expect(state);
        true
    }

    /// The login is over, or given up on.
    pub(super) fn stop(&mut self) {
        self.0 = None;
    }
}

/// Finishes the login under way once its receipt is here.
pub(super) fn finish_login(connection: Res<ServerConnection>, mut coming: ResMut<ComingBack>) {
    let Some(receipt) = coming.0.as_ref().and_then(Way::receipt) else {
        return;
    };
    coming.stop();
    connection.link.send(&ClientMessage::FinishLogin(receipt));
}
