//! Handling things (sound effects plan PR 4): picking something up off the
//! ground, dropping it, putting it on, taking it off, throwing it away and
//! pouring, played as the player asks for it (`connection::ToServer`), so it
//! answers the hand at once. Eating and drinking are `busy`'s, from what the
//! server says.

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::ClientMessage;

use crate::common::SoundCue;
use crate::connection::ToServer;
use crate::inventory::Carried;

/// The key a message to the server about things plays by, if any:
/// `worn(item)` says whether the player wears it now.
pub(super) fn item_key(message: &ClientMessage, worn: &dyn Fn(Id) -> bool) -> Option<&'static str> {
    let key = match message {
        ClientMessage::TakeFromGround { .. } | ClientMessage::StackFromGround { .. } => {
            "item.pick_up"
        }
        ClientMessage::DropItem { .. } => "item.drop",
        ClientMessage::WearItem { .. }
        | ClientMessage::WearFromGround { .. }
        | ClientMessage::TieBag { .. } => "item.wear",
        ClientMessage::MoveItem { item, .. } if worn(*item) => "item.take_off",
        ClientMessage::MoveItem { .. } | ClientMessage::StackItem { .. } => "item.move",
        ClientMessage::BinItem { .. } | ClientMessage::BinFromGround { .. } => "item.bin",
        ClientMessage::Pour { .. } | ClientMessage::FillLantern { .. } => "item.pour",
        ClientMessage::FromStack { then, .. } | ClientMessage::PartOfStack { then, .. } => {
            return item_key(&then.message(), worn);
        }
        _ => return None,
    };
    Some(key)
}

/// Plays what the player asks to do with things.
pub(super) fn item_sounds(
    mut to_server: MessageReader<ToServer>,
    carried: Res<Carried>,
    mut cues: MessageWriter<SoundCue>,
) {
    let worn = |id: Id| carried.0.worn.iter().any(|item| item.id == id);
    for ToServer(message) in to_server.read() {
        if let Some(key) = item_key(message, &worn) {
            cues.write(SoundCue::plain(key));
        }
    }
}
