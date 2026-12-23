//! A player killed on Hard or Ironman: what they drop lies under their body
//! (combat feedback plan PR 6) rather than in a bag.

use shared::item::{Item, ItemKind};
use shared::livestock::Stage;

use super::{Shown, lie};
use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;
use crate::storage::SiteId;

/// Leaves the player's body where they died, holding `dropped` (quest items
/// destroyed, as `ground::put_down` does). Its id is new: the player lives
/// on. A body in the wilderness gets them an automatic map mark, as a pile.
pub(crate) fn leave_player(client: &mut Client, world: &mut ServerWorld, dropped: Vec<Item>) {
    let Some(visit) = client.visit.as_ref() else {
        return;
    };
    let (site, index, at) = (visit.ground_site(), visit.index(), visit.spot());
    let loot: Vec<Item> = (dropped.into_iter())
        .filter(|item| !item.is_quest_item())
        .map(|mut item| {
            item.strip_quest_items();
            item
        })
        .collect();
    if loot.is_empty() {
        return;
    }
    let logs = loot.iter().all(|item| item.kind == ItemKind::Log);
    let shown = Shown {
        kind: client.inventory.creature,
        gender: client.sheet.gender,
        appearance: client.sheet.appearance.clone(),
        stage: Stage::Adult,
        heading: client.heading,
        void: false,
    };
    lie((world, site, index), (new_id(), at), shown, None, loot);
    if site == SiteId::Wilderness && index == 0 {
        client.mark_pile(at, logs, world.width);
    }
}
