//! The story's quests, which begin by what a player sees rather than by
//! being offered: "The Broken Gates", to ask Garrick about them (endgame).

use bevy::prelude::*;
use shared::protocol::InnNews;
use shared::tutorial::InnQuest;

use super::news::{tell, tell_book};
use crate::connections::Client;

/// The player has seen a gate that is dark to them, in the Hall, on a planet
/// or in the Astrolabe's window: they have "The Broken Gates" from now on, if
/// they never had it (or gave it up before they last left the inn). It is
/// followed at once, unless they chose another quest to follow or are doing
/// one of the tutorial's. May be called as often as is handy. `false` if the client has gone.
pub(crate) fn ask_about_gates(client: &mut Client) -> bool {
    let quest = InnQuest::BrokenGates;
    let saved = &mut client.inn.tutorial.saved;
    if !saved.book.begin_story(quest) {
        return true;
    }
    if client.character.quests.tracked.is_none() && saved.book.taken.is_none() {
        saved.followed.get_or_insert(quest);
    }
    client.unsaved = true;
    info!("{} began {quest:?}", client.in_log());
    tell_book(client) && tell(client, InnNews::Began(quest))
}
