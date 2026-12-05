//! `server.condition`: sets the condition of a connected player's items
//! (`shared::durability`), for trying the popup's line and the grids' bar
//! before anything wears (durability plan PR 1).

use bevy::prelude::*;
use serde::Deserialize;
use shared::durability::{Condition, FULL};
use shared::id::Id;
use shared::item::Item;

use super::super::{BrpResult, Value, json, params, refused};
use crate::Connections;

#[derive(Deserialize)]
pub(super) struct ConditionParams {
    /// Which connected player, in `server.state`'s order.
    #[serde(default)]
    player: usize,
    /// The item's id (a whole stack); every item carried, worn and in bags
    /// if not given.
    item: Option<String>,
    /// Its condition, in hundredths of a percent (0 to 10000).
    now: u16,
    /// Its ceiling, the same way; 10000 if not given.
    ceiling: Option<u16>,
}

/// `server.condition { "item": "<uuid>", "now": 4000, "ceiling": 9000 }`:
/// sets the condition, tells the player, and answers how many items changed.
pub(super) fn condition(
    In(request): In<Option<Value>>,
    mut connections: ResMut<Connections>,
) -> BrpResult {
    let ConditionParams {
        player,
        item,
        now,
        ceiling,
    } = params(request)?;
    let wanted = match item {
        Some(text) => Some(Id::parse(&text).ok_or_else(|| refused(format!("no id {text}")))?),
        None => None,
    };
    let condition = Condition::new(now, ceiling.unwrap_or(FULL));
    let client = connections
        .clients_mut()
        .get_mut(player)
        .ok_or_else(|| refused(format!("no player {player}")))?;
    let inventory = &mut client.inventory;
    let tops = (inventory.items.iter_mut().map(|placed| &mut placed.item))
        .chain(inventory.worn.iter_mut())
        .chain(inventory.bag_slots.iter_mut());
    let mut changed = 0;
    for item in tops {
        changed += set_within(item, wanted, condition, wanted.is_none());
    }
    if changed == 0 {
        return Err(refused("nothing carried has that id".to_owned()));
    }
    client.unsaved = true;
    client.send_inventory();
    Ok(json!({ "changed": changed }))
}

/// Sets `condition` on `item` if it is `wanted` (with everything stacked on
/// it) or `all` is set, and so on inside it: how many it set.
fn set_within(item: &mut Item, wanted: Option<Id>, condition: Condition, all: bool) -> u32 {
    let all = all || Some(item.id) == wanted;
    let mut changed = 0;
    if all {
        item.condition = condition;
        changed += 1;
    }
    for one in &mut item.above {
        changed += set_within(one, wanted, condition, all);
    }
    for placed in &mut item.contents {
        changed += set_within(&mut placed.item, wanted, condition, all && wanted.is_none());
    }
    changed
}
