//! Lit hearths, forges, furnaces, kilns and fireplaces burn whoever stands
//! in their fire (owner, 2026-12-24; `Piece::fire_cells`): players and mobs
//! alike, `FIRE_HARM` as they come onto it and again each second they stay.
//! Someone flying or floating is above it, and The Way Inn's folk, whom
//! nothing harms, are spared. Mobs' ways go round the same cells
//! (`burning_cells`, `entities::run`).

use std::collections::{BTreeMap, BTreeSet};

use shared::combat::HarmKind;
use shared::flight::Flight;
use shared::furniture::{FIRE_HARM, Holder, Piece};
use shared::id::Id;

use super::benches::fire_lit;
use super::campfires::fire_now;
use super::traps::TrapHit;
use crate::connections::{Client, trapped};
use crate::entities::{Harmer, trapped as mobs};
use crate::storage::SiteId;
use crate::{ServerWorld, TICKS_PER_SECOND};

/// Ticks between a fire's harms, and between looks at which are lit.
const SECOND: u64 = TICKS_PER_SECOND as u64;

/// The cells on fire on each population's level.
pub(crate) type BurningCells = BTreeMap<(SiteId, u32), BTreeSet<(i64, i64)>>;

/// What burns on levels in use and whom it burned lately (never saved).
#[derive(Default)]
pub(crate) struct Burning {
    pub(crate) cells: BurningCells,
    /// The tick `cells` was last looked at.
    looked: Option<u64>,
    /// When each creature in a fire was last harmed by it.
    burnt: BTreeMap<Id, u64>,
}

/// Every tick: the cells on fire looked at again each second, and whoever
/// stands in one harmed, once a second.
pub(crate) fn burn_standing(clients: &mut [Client], world: &mut ServerWorld) {
    let tick = world.action_clock.ticks();
    if (world.burning.looked).is_none_or(|looked| tick >= looked + SECOND || tick < looked) {
        world.burning.cells = burning_cells(world);
        world.burning.looked = Some(tick);
    }
    (world.burning.burnt).retain(|_, last| tick < *last + SECOND);
    burn_players(clients, world, tick);
    burn_mobs(world, tick);
}

/// The cells on fire now on every population's level.
fn burning_cells(world: &mut ServerWorld) -> BurningCells {
    let mut pieces: Vec<((SiteId, u32), Piece)> = Vec::new();
    for (&place, population) in &world.populations.0 {
        let fires = population.level().furniture().filter(|p| p.has_fire());
        pieces.extend(fires.map(|piece| (place, *piece)));
    }
    let now = fire_now(world);
    let mut burning = BurningCells::new();
    for (place, piece) in pieces {
        let key = world.kept_at(place, piece.at);
        let holder = Holder::of(piece.furniture);
        if holder.is_some_and(|holder| fire_lit(world, key, holder, now)) {
            burning.entry(place).or_default().extend(piece.fire_cells());
        }
    }
    burning
}

fn hit() -> TrapHit {
    TrapHit {
        harm: FIRE_HARM,
        ..TrapHit::default()
    }
}

fn burn_players(clients: &mut [Client], world: &mut ServerWorld, tick: u64) {
    for client in clients.iter_mut() {
        let id = client.entity_id();
        if client.is_gone() || client.god_mode || world.burning.burnt.contains_key(&id) {
            continue;
        }
        if client.sheet.levitating() || !in_fire(client, world) {
            continue;
        }
        world.burning.burnt.insert(id, tick);
        trapped::trap_player(client, world, (&hit(), Id::NOBODY), tick);
    }
}

/// Whether a player stands in a lit fire.
fn in_fire(client: &Client, world: &mut ServerWorld) -> bool {
    let Some(visit) = &client.visit else {
        return false;
    };
    let cell = visit.position();
    let Some(here) = visit.held_at(cell.0, cell.1) else {
        return false;
    };
    let now = fire_now(world);
    here.piece.fire_cells().any(|fire| fire == cell) && fire_lit(world, here.key, here.holder, now)
}

fn burn_mobs(world: &mut ServerWorld, tick: u64) {
    let mut caught = Vec::new();
    for (place, cells) in &world.burning.cells {
        let Some(population) = world.populations.0.get(place) else {
            continue;
        };
        for one in &population.mobs {
            let above =
                one.levitating() || one.flight().is_some_and(|flight| flight != Flight::Landed);
            let spared = above || one.inn.is_some() || world.burning.burnt.contains_key(&one.id);
            if cells.contains(&one.position) && !spared {
                caught.push((*place, one.id, one.position, one.kind));
            }
        }
    }
    for (place, id, position, kind) in caught {
        world.burning.burnt.insert(id, tick);
        let by = Harmer {
            id: Id::NOBODY,
            position,
            kind,
            member: None,
            struck: None,
            critical: false,
            how: HarmKind::Blow,
        };
        let index = match place.0 {
            SiteId::Wilderness => 0,
            _ => place.1,
        };
        mobs::trap_mob(world, (place, index), id, &hit(), by, tick);
    }
}

#[cfg(test)]
mod tests;
