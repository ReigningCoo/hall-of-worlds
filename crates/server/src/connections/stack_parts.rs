//! Messages about part of a carried stack (`FromStack`, `PartOfStack`): the part
//! is lifted out on its own, lying where its stack does, then dealt with as
//! anything is. Dropping waits its turn with the player's steps, so a drop's part
//! is lifted only then (`ground::StackPart`).

use bevy::prelude::*;
use shared::protocol::{ClientMessage, PartMove};

use super::{Action, Client};
use crate::ground::{GroundAction, StackPart};
use crate::ids::new_id;

/// The message to answer, with any part of a stack lifted out: the same message
/// if it isn't about one. `Err` once it is dealt with here, saying whether the
/// client is still welcome.
pub(super) fn lift(client: &mut Client, message: ClientMessage) -> Result<ClientMessage, bool> {
    let (part, then) = match message {
        ClientMessage::FromStack { stack, items, then } => (StackPart::Group(stack, items), then),
        ClientMessage::PartOfStack { stack, count, then } => (StackPart::Count(stack, count), then),
        other => return Ok(other),
    };
    if let PartMove::DropItem { item } = then {
        let part = Some(part);
        let action = Action::Ground(GroundAction::Drop { item, part });
        client.waiting.push_back(action);
        return Err(true);
    }
    match part {
        StackPart::Group(stack, items) => {
            client.inventory.lift_group(stack, &items);
            Ok(then.message())
        }
        StackPart::Count(stack, count) => {
            match client.inventory.lift_count(stack, count, &mut new_id) {
                // Named by the server, in place of the client's stand-in.
                Some(id) => Ok(then.naming(id).message()),
                None => {
                    warn!("Refused part of {stack:?}: no {count} there");
                    Err(client.send_inventory())
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
