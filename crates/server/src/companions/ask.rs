//! A client's asks of its companions (`ClientMessage::Companion`): stance,
//! script, toggles, a new name, letting one go, or at The Way Inn calling
//! one or leaving it there (`inn.rs`), training a pet (`training.rs`) or
//! telling it to do a trick it knows. Each is checked to be theirs; scripts
//! and toggles are a hireling's only.

use shared::companion::{CompanionAsk, CompanionRefusal, Trick};
use shared::id::Id;

use super::tell::{tell_all, tell_changed, tell_refused};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::CompanionSave;

/// Answers a client's ask of its companions, in a group of `size` at most.
/// `false` if it has gone.
pub(crate) fn ask(
    client: &mut Client,
    world: &mut ServerWorld,
    ask: CompanionAsk,
    size: u8,
) -> bool {
    let answer = match ask {
        CompanionAsk::Dismiss(id) => return dismiss(client, world, id),
        CompanionAsk::Call(id) => super::inn::call(client, id, size),
        CompanionAsk::Leave(id) => super::inn::leave(client, world, id),
        CompanionAsk::Train { who, trick } => {
            return super::training::start(client, world, who, trick);
        }
        _ => change(client, &ask),
    };
    match answer {
        Ok(id) => {
            client.unsaved = true;
            let kept = client
                .companions
                .kept
                .iter()
                .find(|k| k.save.companion.id == id);
            let Some(save) = kept.map(|kept| kept.save.clone()) else {
                return true;
            };
            tell_changed(client, world, &save)
        }
        Err(why) => tell_refused(client, why),
    }
}

/// Makes the change asked for on the companion's save: its id, or why not.
fn change(client: &mut Client, ask: &CompanionAsk) -> Result<Id, CompanionRefusal> {
    let who = ask.who();
    let save = find(client, who).ok_or(CompanionRefusal::NotYours)?;
    let companion = &mut save.companion;
    match ask {
        CompanionAsk::Stance { stance, .. } => {
            companion.stance = *stance;
            // A stance given calls it back from scouting or a guarded spot.
            if matches!(companion.trick, Some(Trick::Scout | Trick::GuardSpot)) {
                companion.trick = None;
            }
        }
        CompanionAsk::Trick { trick, .. } => companion.take_up(*trick)?,
        CompanionAsk::Script { script, .. } if companion.kind.is_hireling() => {
            companion.script = *script;
        }
        CompanionAsk::Toggles { toggles, .. } if companion.kind.is_hireling() => {
            companion.toggles = *toggles;
        }
        CompanionAsk::Script { .. } | CompanionAsk::Toggles { .. } => {
            return Err(CompanionRefusal::NotHireling);
        }
        CompanionAsk::Rename { name, .. } => {
            companion.name = shared::name::checked(name).map_err(|_| CompanionRefusal::BadName)?;
        }
        CompanionAsk::Dismiss(_)
        | CompanionAsk::Call(_)
        | CompanionAsk::Leave(_)
        | CompanionAsk::Train { .. } => {}
    }
    Ok(who)
}

/// The client's own companion `id`, as saved.
fn find(client: &mut Client, id: Id) -> Option<&mut CompanionSave> {
    let kept = client.companions.kept.iter_mut();
    kept.map(|kept| &mut kept.save)
        .find(|save| save.companion.id == id)
}

/// Lets a companion go: it leaves the level, and is no longer theirs.
fn dismiss(client: &mut Client, world: &mut ServerWorld, id: Id) -> bool {
    let Some(index) = (client.companions.kept.iter()).position(|k| k.save.companion.id == id)
    else {
        return tell_refused(client, CompanionRefusal::NotYours);
    };
    // Someone escorted goes only with its quest (PR 14).
    if client.companions.kept[index].save.companion.kind == shared::companion::CompanionKind::Escort
    {
        return tell_refused(client, CompanionRefusal::EscortStays);
    }
    client.companions.kept.remove(index);
    world.take_escortee(id);
    client.unsaved = true;
    bevy::log::info!("{} let companion {id:?} go", client.in_log());
    tell_all(client, world)
}
