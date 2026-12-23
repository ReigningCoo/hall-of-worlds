//! A new character's welcome (inn folk plan PR 4): they start in their own
//! tier-1 room upstairs (`shared::inn::welcome`), where a Garrick of their
//! own (`garrick.rs`), seen by them alone (`Mob::seen_by`), comes in from the
//! door and walks up to them; then they are told about the inn
//! (`Tutorial::WayInn`, a note in his voice). Once they have read it
//! (`ClientMessage::TutorialRead`) he walks out to the stairs and is gone:
//! the instance's own Garrick carries on downstairs. If they leave the room's
//! floor first, he goes at once.

use shared::id::Id;
use shared::inn::spots::STAIRS;
use shared::protocol::{ServerMessage, Tutorial};
use shared::spot::Spot;

use super::{InnFolks, SECOND};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::Doing;
use crate::storage::SiteId;

/// Times he sets off without getting there before he makes do: talking from
/// where he is, or gone where he is.
const GIVE_UP_AFTER: u8 = 6;
/// Seconds walking before he counts as held up, at a stroll.
const STUCK_AFTER: u64 = 20;

/// One new character's welcome, kept by the player's entity id.
#[derive(Debug)]
pub(crate) struct Welcome {
    place: (SiteId, u32),
    garrick: Id,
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

/// A new character just come into their room: their own Garrick comes in at
/// its door and walks up to them. `false` if there is no level to put him on
/// (they are told at once instead).
pub(crate) fn greet(client: &Client, world: &mut ServerWorld) -> bool {
    let Some(visit) = &client.visit else {
        return false;
    };
    let place = (visit.id(), visit.index());
    let tick = world.action_clock.ticks();
    let mut garrick = super::garrick::garrick(world, shared::inn::welcome().keeper);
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
        stage: Stage::Coming,
        tries: 0,
    };
    (world.populations.3).1.insert(client.entity_id(), welcome);
    true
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

/// Tells each player whose Garrick has come up to them about the inn.
pub(crate) fn tell_welcomes(clients: &mut [Client], world: &mut ServerWorld) {
    let welcomes = &mut (world.populations.3).1;
    for client in clients.iter_mut() {
        if let Some(welcome) = welcomes.get_mut(&client.entity_id())
            && welcome.stage == (Stage::Talking { told: false })
        {
            welcome.stage = Stage::Talking { told: true };
            let _ = (client.link).send(&ServerMessage::Tutorial(Tutorial::WayInn));
        }
    }
}

/// A player has read a note: their Garrick, if he is talking to them, walks
/// out to the stairs.
pub(crate) fn tutorial_read(client: &Client, world: &mut ServerWorld, note: Tutorial) -> bool {
    let Tutorial::WayInn = note;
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
    true
}
