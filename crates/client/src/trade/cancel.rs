//! Cancel, under the Trade button (final trade tweaks, owner): empties the
//! Selling and Buying boxes at once, nothing changing hands, by one ask the
//! server never refuses (`TradeAsk::Clear`, owner 2026-12-17: nothing has
//! left the inventory, so only the marks go). With a character it takes back
//! the own side and unlocks it; with one's own hireling, what is asked of it
//! too.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, TradeAsk};

use super::state::TradeWindow;
use crate::common::Trading;
use crate::connection::ToServer;
use crate::dom::{Dom, UiEvent, UiValue};
use crate::widgets::UiId;

/// Whether there is anything of one's own to cancel: something sold, offered
/// or bought (of one's own hireling too), or one's side locked in.
pub(super) fn cancellable(trading: &Trading) -> bool {
    match &trading.between {
        Some(between) => {
            let asked = between.hireling && !between.theirs.offers.is_empty();
            asked || between.mine.locked || !between.mine.offers.is_empty()
        }
        None => {
            trading.with.is_some() && (!trading.selling.is_empty() || !trading.buying.is_empty())
        }
    }
}

/// The trade emptied here straight away, as the server will: the own side
/// (and with a shop the Buying box) cleared and unlocked.
pub(super) fn cleared(trading: &mut Trading) {
    trading.selling.clear();
    trading.buying.clear();
    if let Some(between) = &mut trading.between {
        between.mine = shared::trade::Side::default();
        if between.hireling {
            between.theirs = shared::trade::Side::default();
        }
    }
}

/// Cancel pressed: everything taken out of the trade.
pub(super) fn press_cancel(
    mut events: MessageReader<UiEvent>,
    mut trading: ResMut<Trading>,
    mut window: ResMut<TradeWindow>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        if event.id != UiId::new("trade", "cancel") || event.value != UiValue::Pressed {
            continue;
        }
        window.said = None;
        window.dirty = true;
        if cancellable(&trading) {
            cleared(&mut trading);
            to_server.write(ToServer(ClientMessage::Trade(TradeAsk::Clear)));
        }
    }
}

/// Cancel is enabled only with something to cancel.
pub(super) fn show_cancel(trading: Res<Trading>, window: Res<TradeWindow>, mut dom: Dom) {
    if window.document.is_none() || !(trading.is_changed() || window.is_changed()) {
        return;
    }
    dom.set_flag("trade/cancel", "disabled", !cancellable(&trading));
}
