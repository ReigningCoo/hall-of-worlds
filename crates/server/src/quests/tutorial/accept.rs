//! Taking Garrick's quest on offer (`InnAsk::Accept`), from within his
//! reach: the room chest is filled (once per character) and the given spell
//! written into the spellbook as it is taken.

use bevy::prelude::*;
use shared::mob::Occupation;
use shared::protocol::QuestRefusal;
use shared::tutorial::InnQuest;

use super::news::{refuse, tell_changed};
use super::talk::beside;
use crate::ServerWorld;
use crate::connections::Client;

/// Takes `quest` (`reach`: beside Garrick; the welcome note and tests leave
/// that out). `false` if the client has gone.
pub(super) fn accept(
    client: &mut Client,
    world: &mut ServerWorld,
    quest: InnQuest,
    reach: bool,
) -> bool {
    if reach && !beside(client, world, Occupation::Innkeeper) {
        warn!(
            "{} took a tutorial quest away from Garrick",
            client.in_log()
        );
        return true;
    }
    if !client.inn.tutorial.saved.book.take(quest) {
        return refuse(client, quest, QuestRefusal::NotOffered);
    }
    info!("{} took tutorial quest {quest:?}", client.in_log());
    taken(client, world, quest)
}

/// What taking `quest` sets out, already taken in the book: the chest's
/// things (once), the spell written. `false` if the client has gone.
pub(super) fn taken(client: &mut Client, world: &mut ServerWorld, quest: InnQuest) -> bool {
    let chapter = quest.chapter();
    client.unsaved = true;
    if !chapter.chest.is_empty() && !client.inn.tutorial.saved.chest_filled {
        super::chest::fill(client, world, &chapter.chest);
        client.inn.tutorial.saved.chest_filled = true;
        client.update_speed(world.action_clock.ticks());
        if !client.send_inventory() {
            return false;
        }
    }
    if let Some(spell) = chapter.spell {
        // Known already (or a full book): nothing to write.
        let written = client.sheet.spellbook.store(spell, None, None);
        if written.is_ok() && !client.send_sheet(world.action_clock.ticks()) {
            return false;
        }
    }
    tell_changed(client, quest)
}
