//! Letting go of a paste on a weapon or ammunition (`Target::Coat`): coated
//! with it (`ClientMessage::Coat`) by `shared::coating`'s rules, or the red
//! line under the clothes saying why not. The paste goes back where it was,
//! and the rest waits for the server's `Inventory`.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::super::hold::Target;
use super::super::{Carried, HeldBy, Holding};
use super::Outbox;
use crate::common::HeldStock;
use crate::connection::ToServer;

/// Coats with the paste held, if it is aimed at something to coat: whether it
/// was (nothing else is then done with it).
pub(super) fn coat_on(
    held: HeldBy,
    aim: Target,
    holding: &mut ResMut<Holding>,
    carried: &ResMut<Carried>,
    held_stock: &mut ResMut<HeldStock>,
    out: &mut Outbox,
) -> bool {
    let Target::Coat { onto, .. } = aim else {
        return false;
    };
    if holding.stock.is_some() {
        // A paste from the ground: only a carried one coats.
        return false;
    }
    // A part of a stack stands for all of it, as for pouring.
    let stack = holding.group.take().map(|(stack, _)| stack);
    let stack = stack.or(holding.counted.take().map(|(stack, _)| stack));
    held_stock.set_if_neq(HeldStock(None));
    let paste = stack.unwrap_or(held.item.id);
    match carried.0.check_coat(paste, onto) {
        Ok(_) => {
            let message = ClientMessage::Coat {
                paste,
                target: onto,
            };
            out.to_server.write(ToServer(message));
        }
        Err(why) => {
            let (note, _, time, _) = &mut out.wear;
            note.say_words(why.words().to_owned(), time.elapsed_secs_f64());
        }
    }
    true
}
