//! What can be done with part of a carried stack (`ClientMessage::FromStack`,
//! `PartOfStack`). A type of its own, not a boxed `ClientMessage`: a message
//! never holds another message, so how deep decoding goes is fixed.

use serde::{Deserialize, Serialize};

use super::{BenchAsk, ClientMessage};
use crate::id::Id;
use crate::item::{Holder, Rotation};
use crate::wear::WearAt;

/// One of the messages about something carried, done with the part lifted out:
/// each is the `ClientMessage` of the same name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartMove {
    MoveItem {
        item: Id,
        to: Holder,
        x: u8,
        y: u8,
        rotation: Rotation,
    },
    StackItem {
        item: Id,
        onto: Id,
    },
    GiveItem {
        item: Id,
        to: Id,
    },
    WearItem {
        item: Id,
        at: WearAt,
    },
    BinItem {
        item: Id,
    },
    DropItem {
        item: Id,
    },
    /// `BenchAsk::Put`: onto a piece with places (a bench, a chest).
    PutOnBench {
        bench: (i64, i64),
        on_top: bool,
        item: Id,
    },
}

impl PartMove {
    /// This message, if it can be done with part of a stack.
    pub fn of(message: &ClientMessage) -> Option<Self> {
        Some(match *message {
            ClientMessage::MoveItem {
                item,
                to,
                x,
                y,
                rotation,
            } => Self::MoveItem {
                item,
                to,
                x,
                y,
                rotation,
            },
            ClientMessage::StackItem { item, onto } => Self::StackItem { item, onto },
            ClientMessage::GiveItem { item, to } => Self::GiveItem { item, to },
            ClientMessage::WearItem { item, at } => Self::WearItem { item, at },
            ClientMessage::BinItem { item } => Self::BinItem { item },
            ClientMessage::DropItem { item } => Self::DropItem { item },
            ClientMessage::Bench(BenchAsk::Put {
                bench,
                on_top,
                item,
            }) => Self::PutOnBench {
                bench,
                on_top,
                item,
            },
            _ => return None,
        })
    }

    /// The message this is, about the item it names.
    pub fn message(self) -> ClientMessage {
        match self {
            Self::MoveItem {
                item,
                to,
                x,
                y,
                rotation,
            } => ClientMessage::MoveItem {
                item,
                to,
                x,
                y,
                rotation,
            },
            Self::StackItem { item, onto } => ClientMessage::StackItem { item, onto },
            Self::GiveItem { item, to } => ClientMessage::GiveItem { item, to },
            Self::WearItem { item, at } => ClientMessage::WearItem { item, at },
            Self::BinItem { item } => ClientMessage::BinItem { item },
            Self::DropItem { item } => ClientMessage::DropItem { item },
            Self::PutOnBench {
                bench,
                on_top,
                item,
            } => ClientMessage::Bench(BenchAsk::Put {
                bench,
                on_top,
                item,
            }),
        }
    }

    /// The same, about the item `id` (a part just lifted out) in place of the
    /// one named (the client's stand-in).
    pub fn naming(mut self, id: Id) -> Self {
        let (Self::MoveItem { item, .. }
        | Self::StackItem { item, .. }
        | Self::GiveItem { item, .. }
        | Self::WearItem { item, .. }
        | Self::BinItem { item }
        | Self::DropItem { item }
        | Self::PutOnBench { item, .. }) = &mut self;
        *item = id;
        self
    }
}

#[cfg(test)]
mod tests;
