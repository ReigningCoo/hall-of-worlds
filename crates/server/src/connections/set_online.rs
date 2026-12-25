//! `SetOnline`: the host asking to open the embedded server to others, or to
//! close it. Only the host may; without the `listen` feature (mobile clients)
//! it never opens.

#[cfg(not(feature = "listen"))]
use bevy::prelude::*;
use shared::protocol::OnlineSettings;
#[cfg(not(feature = "listen"))]
use shared::protocol::{OnlineState, ServerMessage};

use super::Client;

/// Takes the request (for `network::online`, which can reach the ports);
/// `true` as the client stays connected.
pub(super) fn set_online(client: &mut Client, settings: Option<OnlineSettings>) -> bool {
    if !client.host {
        client.log_refused("to open the server to others, which only its host may");
        return true;
    }
    #[cfg(feature = "listen")]
    {
        client.asked_online = Some(settings);
    }
    // Built without the networked side: never open to others. Its client
    // doesn't offer it, so only asking to stay offline is expected.
    #[cfg(not(feature = "listen"))]
    if settings.is_some() {
        warn!("The host asked to open the server to others, which this build can't");
        let failed =
            OnlineState::Failed("this game can't be opened to others on this device".into());
        client.link.send(&ServerMessage::Online(failed));
    }
    true
}
