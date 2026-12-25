//! Trades asked for and not yet answered. Closing the window before the
//! answer comes calls the ask off, so the answer closes the trade again
//! rather than opening the window. A trade opened by the other side (someone
//! set to Allow) was never asked for, and opens the window as ever.

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{ClientMessage, TradeNews};

use super::state::TradeWindow;
use crate::connection::ToServer;

/// What is awaited of the server's word on opening a trade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Awaited {
    /// Whom a trade was last asked for with, until the server answers.
    asked: Option<Id>,
    /// Whom the window was closed on before it did.
    called_off: Option<Id>,
}

impl Awaited {
    /// A trade with `with` was asked for: wanted again if it was called off.
    pub(super) fn ask(&mut self, with: Id) {
        self.asked = Some(with);
        if self.called_off == Some(with) {
            self.called_off = None;
        }
    }

    /// The window was closed: what is still awaited isn't wanted.
    pub(super) fn close(&mut self) {
        if let Some(with) = self.asked.take() {
            self.called_off = Some(with);
        }
    }

    /// Whether a trade with `with` was asked for and isn't answered yet.
    pub(super) fn is_asked(&self, with: Id) -> bool {
        self.asked == Some(with)
    }

    /// Whether a trade with `with` was called off, and hasn't opened since.
    pub(super) fn is_called_off(&self, with: Id) -> bool {
        self.called_off == Some(with)
    }

    /// The server opened a trade with `with`: whether it is still wanted.
    pub(super) fn opened(&mut self, with: Id) -> bool {
        if self.is_called_off(with) {
            self.called_off = None;
            return false;
        }
        if self.asked == Some(with) {
            self.asked = None;
        }
        true
    }

    /// The server refused something: nothing is awaited any more. Whether
    /// the player should be told, which they aren't of a trade called off.
    pub(super) fn refused(&mut self) -> bool {
        self.asked = None;
        self.called_off.take().is_none()
    }

    /// Whether another trade is awaited, which closes any other by itself.
    pub(super) fn is_asking(&self) -> bool {
        self.asked.is_some()
    }
}

/// Whom this news says a trade is open (or being asked for) with.
pub(super) fn opened_with(news: &TradeNews) -> Option<Id> {
    match news {
        TradeNews::Opened { with, .. } | TradeNews::Asking { with } => Some(*with),
        TradeNews::Between(between) => Some(between.with),
        _ => None,
    }
}

/// Notes every trade asked for, whatever asked (a door, the dropdown, chat).
pub(super) fn note_asked(mut sent: MessageReader<ToServer>, mut window: ResMut<TradeWindow>) {
    for ToServer(message) in sent.read() {
        if let ClientMessage::OpenTrade { with } = message {
            window.awaited.ask(*with);
        }
    }
}

#[cfg(test)]
mod tests;
