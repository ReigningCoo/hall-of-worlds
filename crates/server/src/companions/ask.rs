//! A client's asks of its companions (`ClientMessage::Companion`): stance,
//! script, toggles, a new name, or letting one go. Each is checked to be
//! theirs; scripts and toggles are a hireling's only.

use shared::companion::{CompanionAsk, CompanionRefusal};
use shared::id::Id;

use super::tell::{tell_all, tell_changed, tell_refused};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::CompanionSave;

/// Answers a client's ask of its companions. `false` if it has gone.
pub(crate) fn ask(client: &mut Client, world: &mut ServerWorld, ask: CompanionAsk) -> bool {
    if let CompanionAsk::Dismiss(id) = ask {
        return dismiss(client, world, id);
    }
    let answer = change(client, &ask);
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
    let who = match ask {
        CompanionAsk::Stance { who, .. }
        | CompanionAsk::Script { who, .. }
        | CompanionAsk::Toggles { who, .. }
        | CompanionAsk::Rename { who, .. } => *who,
        CompanionAsk::Dismiss(who) => *who,
    };
    let save = find(client, who).ok_or(CompanionRefusal::NotYours)?;
    let companion = &mut save.companion;
    match ask {
        CompanionAsk::Stance { stance, .. } => companion.stance = *stance,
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
        CompanionAsk::Dismiss(_) => {}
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
    client.companions.kept.remove(index);
    world.take_escortee(id);
    client.unsaved = true;
    bevy::log::info!("{} let companion {id:?} go", client.in_log());
    tell_all(client, world)
}
