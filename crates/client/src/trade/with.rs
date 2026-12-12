//! Opening the window on someone by name (chat's `/trade`,
//! `common::OpenTradeWith`): opened if closed, with the Character panel as T
//! opens it, but without choosing the nearest shop; then asked for as
//! choosing them in the dropdown asks. Chat has already checked they are
//! listed, not greyed, and that nothing is in a trade.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::open::open_window;
use super::state::TradeWindow;
use crate::common::{OpenTradeWith, TradePartners, Trading};
use crate::connection::ToServer;
use crate::inventory::OpenCharacter;

pub(super) fn open_with(
    mut asked: MessageReader<OpenTradeWith>,
    partners: Res<TradePartners>,
    (mut window, trading): (ResMut<TradeWindow>, Res<Trading>),
    mut to_server: MessageWriter<ToServer>,
    mut inventory: MessageWriter<OpenCharacter>,
    mut commands: Commands,
) {
    let Some(&OpenTradeWith(with)) = asked.read().last() else {
        return;
    };
    let Some(one) = partners.list.iter().find(|one| one.with == with) else {
        return;
    };
    if one.never || partners.busy {
        return;
    }
    if window.document.is_none() {
        open_window(&mut window, &mut commands);
        // This one, not the nearest shop.
        window.just_opened = false;
        inventory.write(OpenCharacter);
    }
    if trading.with == Some(with) {
        return;
    }
    window.said = None;
    window.dirty = true;
    to_server.write(ToServer(ClientMessage::OpenTrade { with }));
}
