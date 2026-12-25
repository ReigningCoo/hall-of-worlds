//! A client's asks of its companions (`ClientMessage::Companion`): stance,
//! script, toggles, a new name, letting one go (`dismiss.rs`), or at The Way
//! Inn calling one or leaving it there (`inn.rs`), training a pet
//! (`training.rs`), telling it to do a trick it knows, or giving it
//! something to eat, drink, read or learn (`given.rs`), opening and closing
//! its Character panel (`sheet.rs`) and moving its things (`gear_move.rs`). Each is checked to be theirs; scripts
//! and toggles are a hireling's only.

use shared::companion::{CompanionAsk, CompanionRefusal, GearPlace, Trick};
use shared::id::Id;

use super::tell::{tell_changed, tell_refused};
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
        CompanionAsk::Dismiss(id) => return super::dismiss::dismiss(client, world, id),
        CompanionAsk::Call(id) => super::inn::call(client, id, size),
        CompanionAsk::Leave(id) => super::inn::leave(client, world, id),
        CompanionAsk::Train { who, trick } => {
            return super::training::start(client, world, who, trick);
        }
        CompanionAsk::Give { who, item } => {
            let given = super::given::give(client, world, (who, item));
            // What was carried changed, or was put right.
            if !client.send_inventory() {
                return false;
            }
            given
        }
        CompanionAsk::Look(who) => return super::sheet::look(client, world, who),
        CompanionAsk::Unlook(who) => {
            super::sheet::unlook(client, who);
            return true;
        }
        CompanionAsk::Move {
            who,
            item,
            from,
            to,
        } => {
            let moved = super::gear_move::move_gear(client, world, (who, item), (from, to));
            // What was carried changed, or was put right; its panel follows,
            // and the chest when nothing moved.
            super::sheet::tell_again(client, who);
            if moved.is_err() {
                tell_chest_again(client, world, from);
                tell_chest_again(client, world, to);
            }
            if !client.send_inventory() || !super::sheet::tell_sheets(client, world) {
                return false;
            }
            moved.map(|()| who)
        }
        CompanionAsk::Work { who, work } => super::work::ask_work(client, world, who, *work),
        CompanionAsk::StopWork(who) => super::work::stop_work(client, world, who),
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

/// Has what lies in the chest at `place` told again, if it is one: something
/// the client moved out of it, or into it, stays where it was.
fn tell_chest_again(client: &Client, world: &mut ServerWorld, place: GearPlace) {
    let GearPlace::Chest((x, y)) = place else {
        return;
    };
    if let Some(here) = client.visit.as_ref().and_then(|visit| visit.held_at(x, y)) {
        world.bench_changes.push(here.key);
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
        | CompanionAsk::Train { .. }
        | CompanionAsk::Give { .. }
        | CompanionAsk::Look(_)
        | CompanionAsk::Unlook(_)
        | CompanionAsk::Move { .. }
        | CompanionAsk::Work { .. }
        | CompanionAsk::StopWork(_) => {}
    }
    Ok(who)
}

/// The client's own companion `id`, as saved.
fn find(client: &mut Client, id: Id) -> Option<&mut CompanionSave> {
    let kept = client.companions.kept.iter_mut();
    kept.map(|kept| &mut kept.save)
        .find(|save| save.companion.id == id)
}
