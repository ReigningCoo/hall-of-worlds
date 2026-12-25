//! Asking the server to tell the sheets panels want
//! (`common::companions::CompanionSheets`), and to stop when none does.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, ServerMessage};

use crate::common::Session;
use crate::common::companions::{CompanionSheets, OwnCompanions};
use crate::connection::{FromServer, ToServer};

pub(super) fn ask_sheets(
    mut from_server: MessageReader<FromServer>,
    session: Res<Session>,
    owned: Res<OwnCompanions>,
    mut sheets: ResMut<CompanionSheets>,
    mut to_server: MessageWriter<ToServer>,
) {
    let joined = (from_server.read()).any(|told| matches!(told.0, ServerMessage::Welcome { .. }));
    if joined || !session.is_playing() {
        sheets.forget();
    }
    if !session.is_playing() {
        return;
    }
    for ask in sheets.asks(|who| owned.get(who).is_some()) {
        to_server.write(ToServer(ClientMessage::Companion(ask)));
    }
}
