//! Noises players hear but can't see made (sound effects plan PR 3): each
//! tick's noises on a level (`noise::Made`) and sounds of a server's own
//! (`make_sound`) are told to each player there who couldn't see where they
//! came from, if they or their own companions or group members within
//! `sound::LISTEN_CELLS` heard them, as loud as the loudest of them did
//! (`sound::best_share`). Never a player's own noises: their client plays
//! those. The server keeps nothing of it.

use shared::dungeon::Level;
use shared::id::Id;
use shared::noise::Noise;
use shared::protocol::ServerMessage;
use shared::sound::{LISTEN_CELLS, Listener, SoundClass, SoundNews, best_share};
use shared::spot::{CELL_SPAN, Spot as Units};

use super::noise::Made;
use super::{Mob, Someone};
use crate::ServerWorld;
use crate::connections::{Client, Phase};
use crate::storage::SiteId;

/// A sound of a server's own (`SoundClass::Key`), made since the level's mobs
/// last ran: mobs don't hear it.
#[derive(Clone, Debug)]
pub(super) struct Keyed {
    pub(super) class: SoundClass,
    pub(super) at: Units,
    /// How far it carries in the open for normal hearing, in units.
    pub(super) loudness: u32,
}

/// A sound by key (`SoundClass::key`: a server's or a mod's own) made at `at`
/// on `place`, carrying `cells` for normal hearing, for the players there
/// who hear it but can't see it. Whether it was taken: not for a key too
/// long or empty, nor where nobody is.
#[cfg_attr(not(feature = "debug-api"), allow(dead_code))]
pub(crate) fn make_sound(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    key: &str,
    at: Units,
    cells: u32,
) -> bool {
    let (Some(class), Some(population)) =
        (SoundClass::key(key), world.populations.0.get_mut(&place))
    else {
        return false;
    };
    population.sounds.push(Keyed {
        class,
        at,
        loudness: cells * CELL_SPAN as u32,
    });
    true
}

/// What hearing on one level reads.
pub(super) struct Here<'a> {
    pub(super) place: (SiteId, u32),
    pub(super) level: &'a Level,
    pub(super) mobs: &'a [Mob],
    pub(super) everyone: &'a [Someone],
}

impl<'a> Here<'a> {
    pub(super) fn new(
        place: (SiteId, u32),
        level: &'a Level,
        mobs: &'a [Mob],
        everyone: &'a [Someone],
    ) -> Self {
        Self {
            place,
            level,
            mobs,
            everyone,
        }
    }
}

/// Tells every player on `here` of the noises (`made`) and keyed sounds they
/// hear but can't see made.
pub(super) fn tell_heard(clients: &mut [Client], here: &Here, made: &[Made], keyed: &[Keyed]) {
    let sounds: Vec<(SoundClass, Noise, Option<Id>)> = (made.iter())
        .map(|made| (SoundClass::of(&made.noise), made.noise, made.by))
        .chain(keyed.iter().map(|keyed| {
            let noise = Noise {
                // Only its place and loudness count for hearing.
                source: shared::noise::Source::Call,
                at: keyed.at,
                loudness: keyed.loudness,
            };
            (keyed.class.clone(), noise, None)
        }))
        .collect();
    if sounds.is_empty() {
        return;
    }
    for client in clients.iter_mut() {
        if client.phase != Phase::Playing || client.is_gone() {
            continue;
        }
        let me = client.entity_id();
        let cone = client.cone();
        let listeners = listeners_of(client, here);
        let Some(visit) = client
            .visit
            .as_mut()
            .filter(|v| v.population() == here.place)
        else {
            continue;
        };
        let mine = visit.spot().cell();
        for (class, noise, by) in &sounds {
            let cell = noise.at.cell();
            let seen = visit.can_see(cell.0, cell.1) && cone.is_none_or(|cone| cone.sees(noise.at));
            if *by == Some(me)
                || cell == mine
                || seen
                || crate::sites::hidden_in_own_room(Some(here.place), cell)
            {
                continue;
            }
            // Nobody listens for a noise they made themselves (or one made
            // just where they stand: a blow's, a spell's).
            let ears: Vec<Listener> = (listeners.iter())
                .filter(|(id, one)| Some(*id) != *by && one.at != noise.at)
                .map(|(_, listener)| *listener)
                .collect();
            let share = best_share(here.level, noise.at, noise.loudness, &ears);
            if share > 0 {
                client.link.send(&ServerMessage::Sound(SoundNews {
                    class: class.clone(),
                    at: noise.at,
                    loudness: share.min(1000) as u16,
                }));
            }
        }
    }
}

/// Who listens for `client` on `here`: themselves, and their own companions
/// (not knocked out) and group members on the level within `LISTEN_CELLS`.
fn listeners_of(client: &Client, here: &Here) -> Vec<(Id, Listener)> {
    let Some(visit) = client.visit.as_ref() else {
        return Vec::new();
    };
    let me = client.entity_id();
    let at = visit.spot();
    let mine = Listener {
        at,
        hearing: client.inventory.creature.senses().hearing,
    };
    let companions = (here.mobs.iter())
        .filter(|mob| (mob.companion.as_ref()).is_some_and(|tie| tie.owner == me && !tie.out))
        .map(|mob| (mob.id, mob.spot, mob.kind));
    let mates = (here.everyone.iter())
        .filter(|one| one.level == Some(here.place) && client.mates().contains(&one.id))
        .map(|one| (one.id, one.spot, one.look.0));
    let near = (LISTEN_CELLS * CELL_SPAN) as u64;
    let theirs = (companions.chain(mates))
        .filter(|(_, spot, _)| spot.distance(at) <= near)
        .map(|(id, spot, kind)| {
            let hearing = kind.senses().hearing;
            (id, Listener { at: spot, hearing })
        });
    std::iter::once((me, mine)).chain(theirs).collect()
}
