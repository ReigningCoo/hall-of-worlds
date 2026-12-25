//! Garrick coming up to someone in their own room: a new character's welcome
//! (inn folk plan PR 4), who starts in the tier-1 room upstairs
//! (`shared::inn::welcome`), and the first few times someone wakes there after
//! dying (`storage::DeathsSave`). A Garrick of their
//! own (`garrick.rs`), seen by them alone (`Mob::seen_by`), comes in from the
//! door and walks up to them; then they are told what he says (a `Tutorial`
//! note in his voice). Once they have read it
//! (`ClientMessage::TutorialRead`) he walks out to the stairs and is gone:
//! the instance's own Garrick carries on downstairs. If they leave the room's
//! floor first, he goes at once.

use shared::id::Id;
use shared::inn::spots::STAIRS;
use shared::protocol::{ServerMessage, Tutorial};
use shared::spot::Spot;

use super::{InnFolks, SECOND};
use crate::ServerWorld;
use crate::connections::{Client, Phase};
use crate::entities::Doing;
use crate::storage::SiteId;

/// Times he sets off without getting there before he makes do: talking from
/// where he is, or gone where he is.
const GIVE_UP_AFTER: u8 = 6;
/// Seconds walking before he counts as held up, at a stroll.
const STUCK_AFTER: u64 = 20;

/// One visit of his, kept by the player's entity id.
#[derive(Debug)]
pub(crate) struct Welcome {
    place: (SiteId, u32),
    garrick: Id,
    /// What he says.
    note: Tutorial,
    stage: Stage,
    tries: u8,
}

/// How far along it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// Walking up to them.
    Coming,
    /// Beside them, the note told yet or not.
    Talking { told: bool },
    /// Out to the stairs, once it has been read.
    Leaving,
}

impl Welcome {
    /// The site (inn instance) it is in.
    pub(crate) fn site(&self) -> SiteId {
        self.place.0
    }
}

/// Someone playing: their entity id, level and cell.
pub(crate) type Player = (Id, Option<(SiteId, u32)>, (i64, i64));

/// Someone just come into the inn, in their own room, with something for
/// Garrick to say to them: a new character's welcome, or about their last
/// death (kept until told, so also on coming back). `false` if the client has
/// gone.
pub(crate) fn greet_in_room(client: &mut Client, world: &mut ServerWorld) -> bool {
    let new = std::mem::take(&mut client.inn.welcome);
    let note = match new {
        true => Some(Tutorial::WayInn),
        false => {
            (client.endgame.saved.deaths.owed()).filter(|_| crate::sites::inn::in_own_room(client))
        }
    };
    let Some(note) = note else {
        return true;
    };
    greet(client, world, note) || {
        told(client);
        client.link.send(&ServerMessage::Tutorial(note))
    }
}

/// Garrick has nothing left to say about their last death.
fn told(client: &mut Client) {
    client.unsaved |= std::mem::take(&mut client.endgame.saved.deaths.untold);
}

/// Their own Garrick comes in at the door of the client's room and walks up to
/// them, to say `note`; one who was with them already goes. `false` if there is
/// no level to put him on (they are told at once instead).
fn greet(client: &Client, world: &mut ServerWorld, note: Tutorial) -> bool {
    let Some(visit) = &client.visit else {
        return false;
    };
    let place = (visit.id(), visit.index());
    let tick = world.action_clock.ticks();
    if let Some(before) = (world.populations.3).1.remove(&client.entity_id())
        && let Some(population) = world.populations.0.get_mut(&before.place)
    {
        population.take_mob(before.garrick);
    }
    let from = comes_in(client);
    let mut garrick = super::garrick::garrick(world, from);
    garrick.seen_by = Some(client.entity_id());
    garrick.walk_to(visit.position(), tick);
    let id = garrick.id;
    let Some(population) = world.populations.0.get_mut(&place) else {
        return false;
    };
    population.add_mob(garrick, tick);
    let welcome = Welcome {
        place,
        garrick: id,
        note,
        stage: Stage::Coming,
        tries: 0,
    };
    (world.populations.3).1.insert(client.entity_id(), welcome);
    true
}

/// Where he comes in: just inside the door of the client's room.
fn comes_in(client: &Client) -> (i64, i64) {
    let tier = client.inn.tiers.current();
    shared::inn::inside_door(tier).unwrap_or_else(|| shared::inn::welcome().keeper)
}

/// Minds every welcome: Garrick walking up to his player, waiting while they
/// read, or walking out to the stairs and gone there.
pub(crate) fn run_welcomes(world: &mut ServerWorld, players: &[Player], tick: u64) {
    let InnFolks(_, welcomes) = &mut world.populations.3;
    let mut done = Vec::new();
    for (player, welcome) in welcomes.iter_mut() {
        let here =
            (players.iter()).find(|(id, level, _)| id == player && *level == Some(welcome.place));
        let population = world.populations.0.get_mut(&welcome.place);
        let index = population
            .as_ref()
            .and_then(|p| p.mobs.iter().position(|m| m.id == welcome.garrick));
        let (Some(&(_, _, cell)), Some(population), Some(index)) = (here, population, index) else {
            // They have left the floor: he goes. He has gone: they are still
            // told, if they haven't been.
            if let Some(population) = world.populations.0.get_mut(&welcome.place) {
                population.take_mob(welcome.garrick);
            }
            match welcome.stage {
                Stage::Coming if here.is_some() => welcome.stage = Stage::Talking { told: false },
                Stage::Talking { told: false } if here.is_some() => {}
                _ => done.push(*player),
            }
            continue;
        };
        let mob = &mut population.mobs[index];
        if let Doing::GoingHome { since } = mob.doing
            && tick.saturating_sub(since) > STUCK_AFTER * SECOND
        {
            mob.doing = Doing::Idle;
        }
        let at = mob.position;
        let walking = mob.doing != Doing::Idle;
        match welcome.stage {
            Stage::Coming => {
                let beside = (cell.0 - at.0).abs().max((cell.1 - at.1).abs()) <= 1;
                if beside || (!walking && welcome.tries >= GIVE_UP_AFTER) {
                    mob.doing = Doing::Idle;
                    mob.face(Spot::middle_of(cell));
                    welcome.stage = Stage::Talking { told: false };
                    welcome.tries = 0;
                } else if !walking {
                    welcome.tries += 1;
                    mob.walk_to(cell, tick);
                    population.wake(welcome.garrick, tick);
                }
            }
            Stage::Talking { .. } => mob.face(Spot::middle_of(cell)),
            Stage::Leaving if at == STAIRS || (!walking && welcome.tries >= GIVE_UP_AFTER) => {
                population.take_mob(welcome.garrick);
                done.push(*player);
            }
            Stage::Leaving if !walking => {
                welcome.tries += 1;
                mob.walk_to(STAIRS, tick);
                population.wake(welcome.garrick, tick);
            }
            Stage::Leaving => {}
        }
    }
    for player in done {
        welcomes.remove(&player);
    }
}

/// Tells each player whose Garrick has come up to them what he says. Someone
/// who left before he could about their last death won't hear of it.
pub(crate) fn tell_welcomes(clients: &mut [Client], world: &mut ServerWorld) {
    let welcomes = &mut (world.populations.3).1;
    for client in clients.iter_mut() {
        let Some(welcome) = welcomes.get_mut(&client.entity_id()) else {
            if client.phase == Phase::Playing && client.inn.moving.is_none() {
                told(client);
            }
            continue;
        };
        if welcome.stage == (Stage::Talking { told: false }) {
            welcome.stage = Stage::Talking { told: true };
            let _ = (client.link).send(&ServerMessage::Tutorial(welcome.note));
            told(client);
        }
    }
}

/// A player has read a note: their Garrick, if he is talking to them, walks
/// out to the stairs.
pub(crate) fn tutorial_read(client: &Client, world: &mut ServerWorld) {
    if let Some(welcome) = (world.populations.3).1.get_mut(&client.entity_id())
        && matches!(welcome.stage, Stage::Talking { told: true })
    {
        welcome.stage = Stage::Leaving;
        welcome.tries = 0;
        if let Some(population) = world.populations.0.get_mut(&welcome.place)
            && let Some(mob) = population.mobs.iter_mut().find(|m| m.id == welcome.garrick)
        {
            mob.doing = Doing::Idle;
        }
    }
}
