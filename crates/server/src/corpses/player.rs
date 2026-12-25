//! A player killed on Hard or Ironman: what they drop lies under their body
//! (combat feedback plan PR 6) rather than in a bag; or, where nothing left
//! lying would last, is put away in their own room at The Way Inn.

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
/// Where nothing would last (`lasts_here`) it goes into their own room at The
/// Way Inn instead, where they wake, unless they died for good (`permanent`).
pub(crate) fn leave_player(
    client: &mut Client,
    world: &mut ServerWorld,
    dropped: Vec<Item>,
    permanent: bool,
) {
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
    if !permanent && !lasts_here(client) {
        crate::sites::keep_in_own_room(client, world, loot);
        return;
    }
    let Some(visit) = client.visit.as_ref() else {
        return;
    };
    let (site, index, at) = (visit.ground_site(), visit.index(), visit.spot());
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

/// Whether what is left lying where the player is stays there to be come back
/// for: on a level, but not in the inn, cleared and closed behind them, nor in
/// a made area, forgotten when left. The world map and the Hall have no ground.
fn lasts_here(client: &Client) -> bool {
    (client.visit.as_ref()).is_some_and(|visit| !visit.id().is_inn() && !visit.id().is_made_area())
}
