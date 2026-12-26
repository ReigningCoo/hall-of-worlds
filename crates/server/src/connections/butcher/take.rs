//! Taking a part, its time already spent: checked again (someone else may
//! have taken it, or the player moved off), made into an item at the quality
//! this player takes it at (spoiled as long as a snare's catch has been dead),
//! carried or put down under them, and Butchery
//! practised.

use shared::butchery::{BUTCHERY, TAKE_PRACTICE, new_part_item};
use shared::id::Id;
use shared::protocol::{ButcherNews, ServerMessage};
use shared::skill::SkillId;

use super::{Client, butchery, in_reach, refuse, show_parts};
use crate::ServerWorld;
use crate::ids::new_id;

/// Takes the part in `slot` of `corpse`. Whether the client is still there,
/// and what it cost (already spent).
pub(super) fn take_now(
    client: &mut Client,
    world: &mut ServerWorld,
    corpse: Id,
    slot: u8,
) -> (bool, u32) {
    let skill = butchery(client);
    let made_at = Some(world.made_now());
    let now = crate::quests::unix_now().max(0) as u64;
    let celsius = world.habitat_at(client.world_position()).celsius;
    let Some(found) = in_reach(client, world, corpse) else {
        return (
            refuse(client, corpse, Some(slot), "gone or out of reach"),
            0,
        );
    };
    let offer = found.corpse.offer(slot, skill);
    let Some((name, quality)) = offer.and_then(|o| o.taking.quality().map(|q| (o.name, q))) else {
        return (refuse(client, corpse, Some(slot), "gone or beyond them"), 0);
    };
    let (animal, coat) = (found.corpse.animal.clone(), found.corpse.coat);
    let Some(part) = found.corpse.take(slot) else {
        return (refuse(client, corpse, Some(slot), "gone"), 0);
    };
    // One alive in a snare is killed first; one dead there has spoiled since.
    found.kill(now);
    let spoiled = found.spoiled_for(now);
    let mut item = new_part_item(
        (&animal, coat),
        &part,
        (name.clone(), quality),
        new_id(),
        made_at,
    );
    item.decay(spoiled, now, celsius);
    if let Err(item) = client.inventory.give(item, world.stacks, &mut new_id) {
        crate::ground::put_down(client, world, item);
        client.ground_told.again = true;
    }
    let tick = world.action_clock.ticks();
    if let Some(skill) = SkillId::find(BUTCHERY) {
        let amount = client.learning.skills.take(skill, TAKE_PRACTICE, tick);
        client.sheet.skills.practise(skill, amount);
        client.sheet.skills.used(skill, client.activity.played);
    }
    client.unsaved = true;
    client.update_speed(tick);
    let taken = ButcherNews::Taken { corpse, slot, name };
    let told = client.link.send(&ServerMessage::Butcher(taken))
        && client.send_inventory()
        && client.send_sheet(tick)
        && show_parts(client, world, corpse);
    (told, 0)
}
