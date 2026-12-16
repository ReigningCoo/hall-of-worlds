//! Telling a client of its companions (`ServerMessage::Companion`).

use shared::companion::{CompanionNews, CompanionRefusal, Owned};
use shared::protocol::ServerMessage;

use super::look::look_of;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::CompanionSave;

/// One companion as told. Every one is with its owner until they can be
/// kept at The Way Inn (PR 7).
fn owned(world: &ServerWorld, save: &CompanionSave) -> Owned {
    Owned {
        companion: save.companion.clone(),
        look: look_of(world, save),
        with_you: true,
    }
}

/// Tells the client of all its companions, if it hasn't been told since
/// joining. `false` if it has gone.
pub(super) fn tell_all_once(client: &mut Client, world: &ServerWorld) -> bool {
    match client.companions.told {
        true => true,
        false => tell_all(client, world),
    }
}

/// Tells the client of all its companions (one joined or went).
pub(super) fn tell_all(client: &mut Client, world: &ServerWorld) -> bool {
    client.companions.told = true;
    let all = (client.companions.kept.iter())
        .map(|kept| owned(world, &kept.save))
        .collect();
    let news = CompanionNews::All(all);
    client.link.send(&ServerMessage::Companion(news))
}

/// Tells the client one companion has changed.
pub(super) fn tell_changed(client: &mut Client, world: &ServerWorld, save: &CompanionSave) -> bool {
    let news = CompanionNews::Changed(Box::new(owned(world, save)));
    client.link.send(&ServerMessage::Companion(news))
}

/// Tells the client why its ask came to nothing.
pub(super) fn tell_refused(client: &mut Client, why: CompanionRefusal) -> bool {
    let news = CompanionNews::Refused(why);
    client.link.send(&ServerMessage::Companion(news))
}
