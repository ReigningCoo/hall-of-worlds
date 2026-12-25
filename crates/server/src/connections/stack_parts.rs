//! Messages about part of a carried stack (`FromStack`, `PartOfStack`): the part
//! is lifted out on its own, lying where its stack does, then dealt with as
//! anything is. Dropping waits its turn with the player's steps, so a drop's part
//! is lifted only then (`ground::StackPart`).

use bevy::prelude::*;
use shared::id::Id;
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
    let waits = match then {
        PartMove::DropItem { item } => {
            let part = Some(part.clone());
            Some(Action::Ground(GroundAction::Drop { item, part }))
        }
        PartMove::PutOnBench {
            bench,
            on_top,
            item,
        } => {
            let part = part.clone();
            Some(Action::PutPart {
                bench,
                on_top,
                item,
                part,
            })
        }
        _ => None,
    };
    if let Some(action) = waits {
        client.queue(action);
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

/// Lifts out what `item` stands for now that its turn has come: `part` of a
/// stack, or without one `item` with everything above it. Its id, or `None`
/// if there is no such part.
pub(crate) fn lift_now(client: &mut Client, item: Id, part: Option<StackPart>) -> Option<Id> {
    match part {
        Some(StackPart::Group(stack, items)) => {
            client.inventory.lift_group(stack, &items);
            Some(item)
        }
        Some(StackPart::Count(stack, count)) => {
            client.inventory.lift_count(stack, count, &mut new_id)
        }
        None => {
            client.inventory.lift_part(item);
            Some(item)
        }
    }
}

#[cfg(test)]
mod tests;
