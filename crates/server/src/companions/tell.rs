//! Telling a client of its companions (`ServerMessage::Companion`).

use shared::companion::{CompanionNews, CompanionRefusal, Owned};
use shared::protocol::ServerMessage;

use super::look::look_of;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::CompanionSave;

/// One companion as told: with its owner, or kept at The Way Inn.
fn owned(world: &ServerWorld, save: &CompanionSave) -> Owned {
    Owned {
        companion: save.companion.clone(),
        look: look_of(world, save),
        with_you: !save.at_inn,
        waiting: save.waiting,
        kit: kit_of(world, save),
    }
}

/// A hireling's kit (PR 12): what scripts it has what it needs for.
fn kit_of(world: &ServerWorld, save: &CompanionSave) -> Option<shared::companion::Kit> {
    if save.companion.kind != shared::companion::CompanionKind::Hireling {
        return None;
    }
    let body = crate::entities::companion::CompanionBody {
        kind: save.creature,
        gender: save.gender,
        seed: save.seed,
        quality: save.quality,
        job: save.companion.job,
    };
    let who = (save.companion.id, save.companion.owner.0);
    let kit = crate::entities::companion::companion_kit(&world.populations.5, who, body);
    // Its own gear once made (PR 13), with what it was given.
    let kit = match &save.gear {
        Some(gear) => kit.with_gear(crate::entities::companion::gear_kinds(gear)),
        None => kit,
    };
    // A thinker by its own sheet, once rolled (companions' home plan PR 4).
    // Casting what its spellbook lets it (PR 5).
    let grimoire = &world.populations.5;
    Some(match (&save.skills, &save.spellbook) {
        (Some(sheet), Some(book)) => (kit.with_skills(sheet)).with_spells(
            crate::entities::companion::book_roles(book, sheet, grimoire),
        ),
        (Some(sheet), None) => kit.with_skills(sheet),
        (None, _) => kit,
    })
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
