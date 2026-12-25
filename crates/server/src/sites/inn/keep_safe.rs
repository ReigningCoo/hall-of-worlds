//! What a character drops on dying where nothing left lying would last (the
//! world map, the Hall, the inn itself): put away in their own room, where
//! they wake.

use shared::inn::UPSTAIRS;
use shared::item::Item;

use super::gather::put_away;
use super::keep_own_room;
use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::benches::lay_down_held;
use crate::storage::SiteId;

/// Puts `items` in the client's own room, wherever they are: in its copy kept
/// by `world` (the home world) while they are in the inn, else in what is
/// saved with them, which the copy is made from as they come in.
pub(crate) fn keep_in_own_room(client: &mut Client, world: &mut ServerWorld, mut items: Vec<Item>) {
    items.iter_mut().for_each(lay_down_held);
    let tiers = client.inn.tiers;
    let copy =
        (client.character_id.map(SiteId::InnRoom)).filter(|&id| world.own_room(id).is_some());
    match copy {
        Some(id) => {
            let save = world.site_mut(id).levels.entry(UPSTAIRS).or_default();
            put_away(save, tiers, items);
            keep_own_room(client, world);
        }
        None => put_away(&mut client.inn.room, tiers, items),
    }
    client.ground_told.again = true;
    client.unsaved = true;
}
