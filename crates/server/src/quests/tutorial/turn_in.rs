//! Handing Garrick's quest in (`InnAsk::TurnIn`) once every step is done,
//! from within his reach. The reward is all or nothing, as town quests'
//! (owner): if it doesn't all fit in what is carried, he keeps it and the
//! quest stays ready until it does.

use bevy::prelude::*;
use shared::mob::Occupation;
use shared::protocol::{InnNews, QuestRefusal};
use shared::tutorial::InnQuest;

use super::gifts::gift_items;
use super::news::{refuse, tell, tell_changed};
use super::talk::beside;
use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;

/// Hands in `quest` (`reach`: beside Garrick; tests leave that out). `false`
/// if the client has gone.
pub(super) fn turn_in(
    client: &mut Client,
    world: &mut ServerWorld,
    quest: InnQuest,
    reach: bool,
) -> bool {
    if reach && !beside(client, world, Occupation::Innkeeper) {
        warn!(
            "{} handed in a tutorial quest away from Garrick",
            client.in_log()
        );
        return true;
    }
    let book = &client.inn.tutorial.saved.book;
    if book.taken != Some(quest) || !book.is_ready() {
        return refuse(client, quest, QuestRefusal::NotReady);
    }
    let mut inventory = client.inventory.clone();
    let made_at = world.made_now();
    for gift in &quest.chapter().reward {
        for item in gift_items(gift, client.inventory.creature, made_at) {
            if inventory.give(item, world.stacks, &mut new_id).is_err() {
                return refuse(client, quest, QuestRefusal::NoRoom);
            }
        }
    }
    client.inventory = inventory;
    let saved = &mut client.inn.tutorial.saved;
    saved.book.turn_in(quest);
    saved.tracked = false;
    client.unsaved = true;
    info!("{} handed in tutorial quest {quest:?}", client.in_log());
    client.update_speed(world.action_clock.ticks());
    client.send_inventory() && tell(client, InnNews::TurnedIn(quest)) && tell_changed(client, quest)
}
