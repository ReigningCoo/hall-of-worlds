//! The welcome note read (`ClientMessage::TutorialRead`): it is done, and
//! the first quest, "A Room of Your Own", is taken with it (its chest filled)
//! if none is under way. The note's own line about the chest is the
//! client's (`tutorial.ftl`'s `inn-welcome-chest`).

use shared::protocol::Tutorial;
use shared::tutorial::InnQuest;

use super::news::tell_book;
use crate::ServerWorld;
use crate::connections::Client;

/// A note was read: Garrick leaves (`sites::inn::tutorial_read`) and, for
/// the welcome note, his first quest is taken. `false` if the client has gone.
pub(crate) fn read_note(client: &mut Client, world: &mut ServerWorld, note: Tutorial) -> bool {
    crate::sites::inn::tutorial_read(client, world);
    note != Tutorial::WayInn || read_welcome(client, world)
}

/// The welcome note was read. `false` if the client has gone.
fn read_welcome(client: &mut Client, world: &mut ServerWorld) -> bool {
    if !client.inn.tutorial.saved.book.read_welcome() {
        return true;
    }
    client.unsaved = true;
    if client.inn.tutorial.saved.book.taken == Some(InnQuest::Room) {
        bevy::log::info!("{} took tutorial quest Room", client.in_log());
        return super::accept::taken(client, world, InnQuest::Room) && tell_book(client);
    }
    tell_book(client)
}
