//! Letting a companion go (companions' home plan PR 3): a hireling hands
//! back what its owner locked on it, as theirs to choose, into the receive
//! box, unlocked; it keeps the rest. Someone escorted goes only with its
//! quest (companions plan PR 14).

use shared::companion::{CompanionKind, CompanionRefusal};
use shared::id::Id;
use shared::item::{Inventory, Item};

use super::tell::{tell_all, tell_refused};
use crate::ServerWorld;
use crate::connections::Client;

/// Lets companion `id` go: it leaves the level, and is no longer theirs.
/// `false` if the client has gone.
pub(super) fn dismiss(client: &mut Client, world: &mut ServerWorld, id: Id) -> bool {
    let Some(index) = (client.companions.kept.iter()).position(|k| k.save.companion.id == id)
    else {
        return tell_refused(client, CompanionRefusal::NotYours);
    };
    let save = &client.companions.kept[index].save;
    if save.companion.kind == CompanionKind::Escort {
        return tell_refused(client, CompanionRefusal::EscortStays);
    }
    let here = client.visit.as_ref().map(|visit| visit.population());
    let gear = here
        .and_then(|place| world.companion_held(place, id))
        .or_else(|| save.gear.clone());
    let back = gear.as_ref().map(locked_in).unwrap_or_default();
    client.companions.kept.remove(index);
    world.take_escortee(id);
    client.unsaved = true;
    bevy::log::info!(
        "{} let companion {id:?} go, {} locked things handed back",
        client.in_log(),
        back.len()
    );
    crate::connections::hand_to_receive_box(client, back) && tell_all(client, world)
}

/// What is locked in `gear`, each with all in it, unlocked: the outermost
/// of anything locked inside something locked.
fn locked_in(gear: &Inventory) -> Vec<Item> {
    fn gather(item: &Item, found: &mut Vec<Item>) {
        if item.locked {
            let mut back = item.clone();
            back.set_locked(false);
            found.push(back);
        } else {
            (item.contents.iter()).for_each(|placed| gather(&placed.item, found));
        }
    }
    let mut found = Vec::new();
    (gear.clone().spilled().iter()).for_each(|item| gather(item, &mut found));
    found
}
