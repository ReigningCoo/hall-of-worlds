//! Handing a quest in at its giver's door once every step is done: the
//! reward is all or nothing (owner), so if it doesn't all fit in what the
//! player carries, the giver keeps it and the quest stays ready ("?") until it
//! does. Gathering steps' herbs are counted again and exactly as many as
//! asked are taken, the poorest first (`HerbAsk::take`); too few is Not Ready.
//! Then the giver tells the ending, standing rises in the town, and the
//! quest's deeds move the character's alignment.

use bevy::prelude::*;
use shared::item::{Item, coin_items};
use shared::protocol::{QuestNews, QuestRefusal, ServerMessage};
use shared::quest::{Quest, QuestId, QuestKind};
use shared::story::RewardPart;

use super::accept::refuse;
use super::standing::{FOR_DAILY, FOR_QUEST, add};
use super::{cache, done_flags, log, tell_markers};
use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;

/// Hands in `id` (`reach`: from beside the giver's door; the debug API leaves
/// that out). `false` if the client has gone.
pub(crate) fn turn_in(
    client: &mut Client,
    world: &mut ServerWorld,
    id: QuestId,
    now: i64,
    reach: bool,
) -> bool {
    // Asked before the quest is made, which takes its whole town.
    if !client.character.quests.taken.contains_key(&id) {
        return refuse(client, id, QuestRefusal::NotReady);
    }
    let Some(quest) = cache::quest(world, id) else {
        return true;
    };
    if reach && !crate::sites::beside_giver(client, world, id.town, quest.building) {
        warn!("{} handed in a quest away from its giver", client.in_log());
        return true;
    }
    // Gathering steps by what is carried now.
    super::herbs::recount(client, &quest);
    let ready = (client.character.quests.taken.get(&id))
        .is_some_and(|progress| quest.ready_to_turn_in(&done_flags(&quest, &progress.counts)));
    if !ready {
        return refuse(client, id, QuestRefusal::NotReady);
    }
    // The quest's own items go back to the giver first (a delivery's parcel
    // is long gone; anything found is handed over).
    let mut inventory = client.inventory.clone();
    inventory.remove_quest_items(id);
    // Each gathering step's herbs, exactly as many as asked, the poorest first.
    for step in &quest.steps {
        if let (Some(ask), Some(count)) = (&step.herb, step.count)
            && !ask.take(&mut inventory, count, &mut new_id)
        {
            return refuse(client, id, QuestRefusal::NotReady);
        }
    }
    let (prizes, set_item) = super::prize::prize_items(client, world, &quest);
    for item in reward_items(world, &quest).into_iter().chain(prizes) {
        if inventory.give(item, world.stacks, &mut new_id).is_err() {
            return refuse(client, id, QuestRefusal::NoRoom);
        }
    }
    client.inventory = inventory;
    if set_item {
        client.character.quests.set_item = Some(id);
    }
    finish(client, &quest, now);
    info!("{} handed in quest {id:?}", client.in_log());
    // A quest handed in is a deed for hirelings with them (companions PR 11).
    if !crate::companions::deed(client, world) {
        return false;
    }
    if !super::dungeon::quest_ended(client, world, id) {
        return false;
    }
    client.update_speed(world.action_clock.ticks());
    client.send_inventory()
        && client.link.send(&ServerMessage::Quest(QuestNews::TurnedIn {
            id,
            ending: quest.ending.clone(),
        }))
        && log::tell_handed_in(client, world, &quest)
        && tell_markers(client, world, id.town, now)
}

/// The coins the giver hands over, as the fewest stacks (`prize` makes the
/// artifact line's items).
fn reward_items(world: &ServerWorld, quest: &Quest) -> Vec<Item> {
    let copper: u64 = (quest.reward.iter())
        .map(|part| match part {
            RewardPart::Coins(copper) => *copper,
            _ => 0,
        })
        .sum();
    coin_items(
        copper,
        world.stacks.most,
        Some(world.made_now()),
        &mut new_id,
    )
}

/// The quest is done: kept as done (dailies counted by giver), standing in its
/// town rises, and its deeds move alignment.
fn finish(client: &mut Client, quest: &Quest, now: i64) {
    let book = &mut client.character.quests;
    book.taken.remove(&quest.id);
    book.ended.remove(&quest.id);
    let points = if quest.kind == QuestKind::Daily {
        let daily = book
            .dailies
            .entry((quest.id.town, quest.building))
            .or_default();
        daily.count += 1;
        daily.last = now;
        FOR_DAILY
    } else {
        book.done.insert(quest.id, now);
        FOR_QUEST
    };
    add(book, quest.id.town, points);
    if let Some(alignment) = client.sheet.alignment.as_mut() {
        for deed in &quest.deeds {
            *alignment = alignment.after(*deed);
        }
    }
    client.unsaved = true;
}
