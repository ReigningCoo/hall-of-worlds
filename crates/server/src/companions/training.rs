//! Training a pet (companions plan PR 9, `shared::companion::training`): a
//! session asked for (`CompanionAsk::Train`) for a pet with its owner, up
//! and beside them, in a trick it may still learn by its Intellect; it lasts
//! `TRAIN_SECONDS`, broken off if either moves away or the pet is knocked
//! out; then it brings the trick nearer by their Training and its Intellect,
//! practising Training, and once far enough the pet knows it.

use shared::companion::training::{
    TRAIN_PRACTICE, TRAIN_REACH, TRAIN_SECONDS, TRAINING, session_gain,
};
use shared::companion::{CompanionNews, CompanionRefusal, Trained, Trick};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::ServerMessage;
use shared::skill::{SkillId, VALUE_SCALE};

use super::tell::{tell_changed, tell_refused};
use crate::ServerWorld;
use crate::connections::Client;

/// A session going on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Session {
    pub(crate) who: Id,
    pub(crate) trick: Trick,
    /// The action tick it ends.
    pub(crate) ends: u64,
}

/// Starts a session in `trick` for pet `who`, or says why not. `false` if
/// the client has gone.
pub(super) fn start(client: &mut Client, world: &ServerWorld, who: Id, trick: Trick) -> bool {
    match may_start(client, world, who, trick) {
        Ok(()) => {
            let ticks = TRAIN_SECONDS * ACTION_TICKS_PER_SECOND as u64;
            let ends = world.action_clock.ticks() + ticks;
            client.companions.training = Some(Session { who, trick, ends });
            true
        }
        Err(why) => tell_refused(client, why),
    }
}

fn may_start(
    client: &Client,
    world: &ServerWorld,
    who: Id,
    trick: Trick,
) -> Result<(), CompanionRefusal> {
    if client.companions.training.is_some() {
        return Err(CompanionRefusal::Busy);
    }
    let kept = client.companions.kept.iter();
    let save = (kept.map(|kept| &kept.save))
        .find(|save| save.companion.id == who)
        .ok_or(CompanionRefusal::NotYours)?;
    let (beside, intellect) = beside(client, world, who).ok_or(CompanionRefusal::NotBeside)?;
    save.companion.may_train(trick, intellect)?;
    match beside && !save.at_inn && !save.waiting {
        true => Ok(()),
        false => Err(CompanionRefusal::NotBeside),
    }
}

/// Whether pet `who` is up beside the client on their level, and its
/// Intellect; `None` if it isn't on their level.
fn beside(client: &Client, world: &ServerWorld, who: Id) -> Option<(bool, u16)> {
    let visit = client.visit.as_ref()?;
    let population = world.populations.0.get(&visit.population())?;
    let mob = population.mobs.iter().find(|mob| mob.id == who)?;
    let (x, y) = visit.position();
    let near = (mob.position.0 - x).abs().max((mob.position.1 - y).abs()) <= TRAIN_REACH;
    Some((near && !mob.knocked_out(), mob.intellect()))
}

/// Each tick: a session still going is broken off if the pet is no longer
/// beside them; once over, it lands. `false` if the client has gone.
pub(super) fn keep_training(client: &mut Client, world: &ServerWorld, tick: u64) -> bool {
    let Some(session) = client.companions.training else {
        return true;
    };
    let Some((true, intellect)) = beside(client, world, session.who) else {
        client.companions.training = None;
        return told(client, session, Trained::Interrupted);
    };
    if tick < session.ends {
        return true;
    }
    client.companions.training = None;
    land(client, world, session, intellect, tick)
}

/// A session over: the trick nearer, Training practised.
fn land(
    client: &mut Client,
    world: &ServerWorld,
    session: Session,
    intellect: u16,
    tick: u64,
) -> bool {
    let skill = SkillId::find(TRAINING);
    let training = skill.map_or(0, |id| client.sheet.skills.total(id) / VALUE_SCALE);
    crate::connections::tame::practise_animals(client, TRAINING, TRAIN_PRACTICE, tick);
    let kept = client.companions.kept.iter_mut();
    let Some(save) = (kept.map(|kept| &mut kept.save)).find(|s| s.companion.id == session.who)
    else {
        return true;
    };
    let outcome = save
        .companion
        .train(session.trick, session_gain(training, intellect));
    let save = save.clone();
    client.unsaved = true;
    tell_changed(client, world, &save) && client.send_sheet(tick) && told(client, session, outcome)
}

fn told(client: &mut Client, session: Session, outcome: Trained) -> bool {
    let news = CompanionNews::Trained {
        who: session.who,
        trick: session.trick,
        outcome,
    };
    client.link.send(&ServerMessage::Companion(news))
}
