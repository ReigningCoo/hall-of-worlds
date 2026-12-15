//! Each tick (traps plan PR 5): what every player on a level knows of its
//! traps, kept up and told. A known trap within `RECHECK_CELLS` of them is
//! checked again, as it may have gone (forgotten if so); a trap not hidden
//! that they can see is known from then on; and their client is told every
//! trap they know on the level whenever that changes (`ServerMessage::Traps`),
//! with the safeties they have found, and the puzzle parts they know
//! (trap puzzles plan PR 3, `known_parts.rs`). Characters' traps gone past their
//! time are taken off the levels players are on (`own.rs`).

use std::collections::BTreeMap;

use shared::id::Id;
use shared::protocol::ServerMessage;
use shared::trap::{KnownPart, KnownSafety, KnownTrap, SetTrap, Setter, TrapAt};

use super::{TrapPlace, traps_on};
use crate::ServerWorld;
use crate::connections::{Client, Phase};
use crate::sites::Visit;
use crate::storage::SiteId;

/// How near (cells, either way) a player checks again a trap they know.
pub(crate) const RECHECK_CELLS: i64 = 2;

/// The level, and the traps and puzzle parts a client was last told of.
/// `None` off levels.
pub(crate) type TrapsTold = Option<((SiteId, u32), Vec<KnownTrap>, Vec<KnownPart>)>;

/// Keeps every playing client's knowledge of its level's traps, telling it
/// what changed.
pub(crate) fn keep_known_traps(clients: &mut [Client], world: &mut ServerWorld) {
    for client in clients.iter_mut() {
        if client.phase == Phase::Playing {
            keep(client, world);
        }
    }
}

fn keep(client: &mut Client, world: &mut ServerWorld) {
    let Some(mut visit) = client.visit.take() else {
        client.ground_told.traps = None;
        return;
    };
    let level = (visit.id(), visit.index());
    let mut known = BTreeMap::new();
    let now = crate::quests::unix_now().max(0) as u64;
    for place in visit.trap_places() {
        super::expire_traps(world, place, now);
        let traps = traps_on(world, place).to_vec();
        recheck(client, &visit, place, &traps);
        see(client, &mut visit, place, &traps);
        known.extend(known_on(client, &visit, place, &traps));
    }
    let parts = super::known_parts::known_parts(client, &mut visit, world);
    client.visit = Some(visit);
    let told = (level, known.into_values().collect(), parts);
    if client.ground_told.traps.as_ref() != Some(&told) {
        client
            .link
            .send(&ServerMessage::Traps(told.1.clone(), told.2.clone()));
        client.ground_told.traps = Some(told);
    }
}

/// Forgets the traps they knew within `RECHECK_CELLS` that have gone.
fn recheck(client: &mut Client, visit: &Visit, place: TrapPlace, traps: &[SetTrap]) {
    let Some(level) = (client.character.traps.get(&place.site)).and_then(|s| s.get(&place.index))
    else {
        return;
    };
    let (px, py) = visit.position();
    let near = |at: TrapAt| {
        (visit.visit_cell(place, at.cell()))
            .is_some_and(|(x, y)| (x - px).abs().max((y - py).abs()) <= RECHECK_CELLS)
    };
    let gone: Vec<Id> = (level.iter())
        .filter(|(id, known)| near(known.at) && !traps.iter().any(|trap| trap.id == **id))
        .map(|(&id, _)| id)
        .collect();
    for id in gone {
        client.forget_trap(place, id);
    }
}

/// Learns the traps not hidden that they can see.
fn see(client: &mut Client, visit: &mut Visit, place: TrapPlace, traps: &[SetTrap]) {
    for trap in traps.iter().filter(|trap| !trap.hidden) {
        let seen =
            (visit.visit_cell(place, trap.at.cell())).is_some_and(|(x, y)| visit.can_see(x, y));
        if seen {
            client.learn_trap(place, trap, true);
        }
    }
}

/// Every trap they know on `place`, by id, as told: remembered ones (gone or
/// not, as last known) and those known anyway.
fn known_on(
    client: &Client,
    visit: &Visit,
    place: TrapPlace,
    traps: &[SetTrap],
) -> BTreeMap<Id, KnownTrap> {
    let mut known = BTreeMap::new();
    let remembered = (client.character.traps.get(&place.site)).and_then(|s| s.get(&place.index));
    for (&id, trap) in remembered.into_iter().flatten() {
        let live = traps.iter().find(|live| live.id == id);
        if let Some(at) = at_in_visit(visit, place, trap.at) {
            let seen = live.is_some_and(|live| !live.hidden);
            let piece = trap.piece.or(live.filter(|_| seen).map(|live| live.piece));
            let safety = live
                .filter(|_| trap.safety)
                .and_then(|l| safety_in(visit, place, l));
            let own = live.is_some_and(|l| l.setter == Setter::Character(client.entity_id()));
            known.insert(
                id,
                KnownTrap {
                    id,
                    at,
                    piece,
                    seen,
                    safety,
                    own,
                },
            );
        }
    }
    for trap in traps.iter().filter(|trap| client.knows_trap(place, trap)) {
        if known.contains_key(&trap.id) {
            continue;
        }
        if let Some(at) = at_in_visit(visit, place, trap.at) {
            let (id, piece, seen) = (trap.id, Some(trap.piece), !trap.hidden);
            let own = trap.setter == Setter::Character(client.entity_id());
            let safety = own.then(|| safety_in(visit, place, trap)).flatten();
            known.insert(
                id,
                KnownTrap {
                    id,
                    at,
                    piece,
                    seen,
                    safety,
                    own,
                },
            );
        }
    }
    known
}

/// `trap`'s safety as known, its cell on the visit's level.
fn safety_in(visit: &Visit, place: TrapPlace, trap: &SetTrap) -> Option<KnownSafety> {
    let safety = trap.safety?;
    let (x, y) = visit.visit_cell(place, safety.at)?;
    let at = (i32::try_from(x).ok()?, i32::try_from(y).ok()?);
    Some(KnownSafety {
        kind: safety.kind,
        at,
        parts: u8::try_from(trap.part_count()).unwrap_or(u8::MAX),
    })
}

/// Where a trap kept at `at` on `place` is on the visit's level.
fn at_in_visit(visit: &Visit, place: TrapPlace, at: TrapAt) -> Option<TrapAt> {
    let (cx, cy) = at.cell();
    let (vx, vy) = visit.visit_cell(place, (cx, cy))?;
    let (dx, dy) = (vx - i64::from(cx), vy - i64::from(cy));
    let moved = |x: i32, y: i32| -> Option<(i32, i32)> {
        let x = i32::try_from(i64::from(x) + dx).ok()?;
        Some((x, i32::try_from(i64::from(y) + dy).ok()?))
    };
    let (x, y) = moved(cx, cy)?;
    Some(match at {
        TrapAt::Cell { .. } => TrapAt::Cell { x, y },
        TrapAt::Wall { wall, .. } => TrapAt::Wall {
            x,
            y,
            wall: moved(wall.0, wall.1)?,
        },
        TrapAt::Door { .. } => TrapAt::Door { x, y },
        TrapAt::Chest { .. } => TrapAt::Chest { x, y },
    })
}
