//! Letting go of Salt on meat or a raw hide (`Target::Salt`): salted with it
//! (`ClientMessage::Salt`) by `shared::durability`'s rules, or the red line
//! under the clothes saying why not. The Salt goes back where it was, and
//! the rest waits for the server's `Inventory`.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::super::hold::Target;
use super::super::{Carried, HeldBy, Holding};
use super::Outbox;
use crate::common::HeldStock;
use crate::connection::ToServer;

/// Salts with the Salt held, if it is aimed at something to salt: whether it
/// was (nothing else is then done with it).
pub(super) fn salt_on(
    held: HeldBy,
    aim: Target,
    holding: &mut ResMut<Holding>,
    carried: &ResMut<Carried>,
    held_stock: &mut ResMut<HeldStock>,
    out: &mut Outbox,
) -> bool {
    let Target::Salt { onto, .. } = aim else {
        return false;
    };
    if holding.stock.is_some() {
        // Salt from the ground: only carried Salt salts.
        return false;
    }
    // Part of a stack stands for all of it, as for coating: the Salt needed
    // is taken from the whole stack.
    let stack = holding.counted.take().map(|(stack, _)| stack);
    held_stock.set_if_neq(HeldStock(None));
    let salt = stack.unwrap_or(held.item.id);
    match carried.0.check_salt(salt, onto) {
        Ok(_) => {
            let message = ClientMessage::Salt { salt, target: onto };
            out.to_server.write(ToServer(message));
        }
        Err(why) => {
            let (note, _, time, _) = &mut out.wear;
            note.say_words(why.words(), time.elapsed_secs_f64());
        }
    }
    true
}
