//! A spell's missiles in flight (magic plan PR 6): launched by a missile
//! step from each place it starts (`spell::launch`), then flown a stretch
//! every tick (`Path::meets`), landing on the first creature they may hit
//! that is in their way at that moment, or at the end of their way. The
//! caster and every player who can see some of its way are told of each as it
//! is launched, and as it lands (`MissileNews`), so their clients can follow
//! it. The step is done once
//! the last has landed: what they landed on are the next step's targets.

use shared::dungeon::Level;
use shared::facing::Heading;
use shared::id::Id;
use shared::protocol::{MissileId, MissileNews, ServerMessage};
use shared::spell::Look;
use shared::spell::{Path, WhereStep, launch, launch_part};

use super::super::Client;
use super::creatures::Present;
use super::seen::watchers;
use super::spread::MOST_SHOWN;
use super::step::{aimed_of, origins};
use super::{Aimed, Cast, Start};
use crate::TICKS_PER_SECOND;

/// One missile flying.
#[derive(Clone, Debug)]
pub(crate) struct Flying {
    id: MissileId,
    path: Path,
    /// The creature it was launched from, which it never hits.
    from: Option<Id>,
    /// The action tick it was launched on.
    launched: u64,
    /// Units flown so far.
    along: u64,
    /// The players told of it, by id, to be told as it lands.
    told: Vec<Id>,
}

/// The ways the missiles of `step`'s where now due (`Cast::part`) will fly,
/// each with the creature it starts from. None (a first step's Friend or
/// Enemy finding nobody) is a fizzle for the caller.
pub(super) fn missile_paths(
    cast: &Cast,
    (step, present, level): (&WhereStep, &Present, &Level),
    heading: Heading,
) -> Vec<(Path, Option<Id>)> {
    (origins(cast, present, heading).into_iter())
        .filter_map(|(origin, toward)| {
            let path = match cast.part {
                0 => launch(level, step, &origin, toward, &present.creatures)?,
                part => launch_part(level, step, part, &origin, &present.creatures)?,
            };
            Some((path, origin.creature.map(|index| present.ids[index])))
        })
        .collect()
}

/// Launches these missiles for the spell of `caster` (whose next missile is
/// numbered `missiles`), telling those who see it of `MOST_SHOWN` a step at
/// most: the rest fly and hit all the same.
pub(super) fn launch_missiles(
    clients: &mut [Client],
    (caster, missiles): (Id, &mut u32),
    cast: &mut Cast,
    (paths, present): (Vec<(Path, Option<Id>)>, &Present),
    tick: u64,
) {
    let look = Look::from_step(&cast.spell, cast.next);
    for (path, from) in paths {
        let id = MissileId {
            caster,
            number: *missiles,
        };
        *missiles = missiles.wrapping_add(1);
        let watchers = match cast.shown < MOST_SHOWN {
            true => watchers(clients, present, (path.from, path.to)),
            false => Vec::new(),
        };
        cast.shown += 1;
        let news = ServerMessage::Missile(MissileNews::Flying { id, path, look });
        for &player in &watchers {
            clients[player].link.send(&news);
        }
        let told = (watchers.iter())
            .map(|&player| clients[player].entity_id())
            .collect();
        cast.flying.push(Flying {
            id,
            path,
            from,
            launched: tick,
            along: 0,
            told,
        });
    }
    cast.landed.clear();
}

/// Flies each missile on to where it is at `tick`, landing those that meet
/// someone or reach the end of their way. What they all landed on, once the
/// last has landed.
pub(super) fn fly(
    clients: &mut [Client],
    cast: &mut Cast,
    present: &Present,
    tick: u64,
) -> Option<Vec<Aimed>> {
    let creatures = &present.creatures;
    let mut flying = std::mem::take(&mut cast.flying);
    flying.retain_mut(|missile| {
        let millis = tick.saturating_sub(missile.launched) * 1000 / TICKS_PER_SECOND as u64;
        let along = missile.path.along_after(millis);
        let except = missile.from.and_then(|id| present.index_of(id));
        let met = missile
            .path
            .meets((missile.along, along), creatures, except);
        let hit = match met {
            Some((_, index)) => missile.path.hit(creatures, index),
            None if along >= missile.path.length => missile.path.end(),
            None => {
                missile.along = along;
                return true;
            }
        };
        let id = missile.id;
        let news = ServerMessage::Missile(MissileNews::Landed { id, at: hit.at });
        for &player in present.players.iter().flatten() {
            if missile.told.contains(&clients[player].entity_id()) {
                clients[player].link.send(&news);
            }
        }
        let from = Start {
            creature: missile.from,
            at: missile.path.from,
        };
        cast.landed.push(aimed_of(&hit, present, from));
        false
    });
    cast.flying = flying;
    cast.flying
        .is_empty()
        .then(|| std::mem::take(&mut cast.landed))
}

/// Tells every player on the level `message`.
pub(super) fn tell_level(clients: &mut [Client], present: &Present, message: &ServerMessage) {
    for player in present.players.iter().flatten() {
        clients[*player].link.send(message);
    }
}
