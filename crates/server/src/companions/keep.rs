//! Every tick, in each world: companions brought to their owner's level,
//! held off it while they are on the world map or in the Hall, told their
//! owner's side and stance, and taken away once their owner has left; those
//! kept at The Way Inn, or waiting there while their owner is in the Hall or
//! the inn (`waiting.rs`), seen in their room while their owner is upstairs
//! there (`room.rs`), resting.

use std::collections::{BTreeMap, BTreeSet};

use shared::companion::CompanionKind;
use shared::id::Id;
use shared::spot::Spot;

use super::Kept;
use super::room::{keep_in_room, room_cells};
use super::shown::note;
use super::tell::tell_all_once;
use crate::ServerWorld;
use crate::connections::{Client, Phase};
use crate::entities::Mob;
use crate::entities::companion::{
    CompanionBody, Orders, Tie, companion_mob, furthest, hireling_book, hireling_sheet,
};
use crate::storage::SiteId;

/// Keeps the companions of every client in `world` (`clients`), and gets up
/// those knocked out with enough Health back.
pub(crate) fn keep(clients: &mut [Client], world: &mut ServerWorld) {
    let tick = world.action_clock.ticks();
    world.get_companions_up(tick);
    let playing = |client: &&Client| client.phase == Phase::Playing;
    let owned: BTreeMap<Id, Vec<Id>> = (clients.iter().filter(playing))
        .map(|client| (client.entity_id(), client.companions.ids().collect()))
        .collect();
    let people: Vec<Standing> = (clients.iter().filter(playing))
        .filter_map(|client| client.visit.as_ref())
        .map(|visit| (visit.population(), visit.position()))
        .collect();
    for client in clients
        .iter_mut()
        .filter(|client| client.phase == Phase::Playing)
    {
        keep_theirs(client, world, (&owned, &people), tick);
    }
    world.wilderness.areas.forget_parted();
    let wanted: BTreeSet<Id> = owned.into_values().flatten().collect();
    world.sweep_companions(&wanted);
}

/// Where a player stands: their level, and the cell there.
type Standing = ((SiteId, u32), (i64, i64));

/// One client's companions kept: on their level beside them, or held.
fn keep_theirs(
    client: &mut Client,
    world: &mut ServerWorld,
    (owned, people): (&BTreeMap<Id, Vec<Id>>, &[Standing]),
    tick: u64,
) {
    if super::waiting::wait_or_rejoin(client) {
        let _ = super::tell::tell_all(client, world);
    }
    tell_all_once(client, world);
    let _ = super::sheet::tell_sheets(client, world);
    super::leading::practise_leading(client, tick);
    if client.companions.kept.is_empty() {
        return;
    }
    let side = side_of(client, owned);
    let here = client
        .visit
        .as_ref()
        .map(|visit| (visit.population(), visit.spot()));
    let at = client.world_position();
    let room = room_cells(client, world);
    let minutes = world.minutes().max(0.0) as u64;
    // Coins those resting were bringing reach them before they are put away.
    let resting = client.companions.kept.iter();
    let resting: Vec<Id> = resting
        .filter(|kept| kept.save.at_inn || kept.save.waiting)
        .map(|kept| kept.save.companion.id)
        .collect();
    for id in resting {
        super::tricks::coins_back(client, world, id);
    }
    let mut changed = false;
    let mut placed = Vec::new();
    for kept in &mut client.companions.kept {
        let id = kept.save.companion.id;
        changed |= grow(kept, minutes);
        let in_room = match kept.save.at_inn || kept.save.waiting {
            true => match keep_in_room(world, kept, room.as_ref(), at) {
                Some(cell) => Some(cell),
                None => continue,
            },
            false => {
                bring(world, kept, (here, people), at);
                None
            }
        };
        let place = match in_room {
            Some(_) => room.as_ref().map(|(place, _)| *place),
            None => here.map(|(place, _)| place),
        };
        let Some(place) = place else {
            note(kept, world, tick);
            continue;
        };
        let orders = Orders {
            owner_name: &client.name,
            name: &kept.save.companion.name,
            stance: kept.save.companion.stance,
            side: &side,
            kept: in_room,
            trick: kept.save.companion.trick,
            owner_at: here.map(|(_, spot)| spot.cell()),
            facing: client.heading,
            morale: (kept.save.companion.kind.is_hireling())
                .then_some(kept.save.companion.morale.value()),
            script: kept.save.companion.default_script(),
            toggles: kept.save.companion.toggles,
            stage: kept.save.stage,
        };
        if in_room.is_none() {
            placed.push((id, place));
        } else {
            world.rest_companion(place, id, tick);
        }
        if let Some(out) = world.order_companion(place, id, &orders, tick)
            && out != kept.save.out
        {
            kept.save.out = out;
            changed = true;
        }
        // Gear given, taken back or used (PR 13): saved with them.
        if let Some(gear) = world.take_gear_change(place, id) {
            kept.save.gear = Some(gear);
            changed = true;
        }
        // A hireling's sheet practised (companions' home plan PR 4).
        if let Some(skills) = world.take_skills_change(place, id) {
            kept.save.skills = Some(skills);
            changed = true;
        }
        note(kept, world, tick);
    }
    client.unsaved |= changed;
    super::mending::mend_at_inn(client, world, tick);
    super::work::work_for_owner(client, world, tick);
    super::tricks::do_tricks(client, world, &placed, tick);
    let _ = super::training::keep_training(client, world, tick);
    feel_and_pay(client, world, &placed, tick);
}

/// A pet grows up as this world's time (`minutes`) passes. Whether it did.
fn grow(kept: &mut Kept, minutes: u64) -> bool {
    let save = &mut kept.save;
    if save.companion.kind != CompanionKind::Pet {
        return false;
    }
    let who = (save.creature, save.companion.id);
    let now = Some(furthest(save.stage, who, minutes));
    let grew = save.stage != now;
    save.stage = now;
    grew
}

/// Morale moved by fights and low Health, and wages paid (PR 11): each
/// changed is told, those whose morale ran out leave.
fn feel_and_pay(
    client: &mut Client,
    world: &mut ServerWorld,
    placed: &[(Id, (SiteId, u32))],
    tick: u64,
) {
    let mut changed = super::morale::feel(client, world, placed, tick);
    let Some(paid) = super::wages::pay_wages(client, world) else {
        return;
    };
    changed.extend(paid);
    changed.sort_unstable();
    changed.dedup();
    let _ = super::leave::settle_changes(client, world, &changed);
}

/// Everyone on a client's companions' side: them, their group mates, and
/// every companion of theirs in this world.
fn side_of(client: &Client, owned: &BTreeMap<Id, Vec<Id>>) -> Vec<Id> {
    let people = std::iter::once(client.entity_id()).chain(client.mates().iter().copied());
    let mut side = Vec::new();
    for person in people {
        side.push(person);
        side.extend(owned.get(&person).into_iter().flatten().copied());
    }
    side
}

/// An owner's level and where on it they are.
type Place = ((SiteId, u32), Spot);

/// Puts a companion where its owner is: held while they are on no level
/// (`here`), else on their level beside them (`Spot`), on no cell one of
/// `people` stands on, taken from wherever it was, from being held, or made
/// again from its save. Held for now if there is no room beside them.
fn bring(
    world: &mut ServerWorld,
    kept: &mut Kept,
    (here, people): (Option<Place>, &[Standing]),
    at: (i64, i64),
) {
    let id = kept.save.companion.id;
    let found = world.escortee_at(id).map(|(place, _)| place);
    if found.is_some() && found == here.map(|(mine, _)| mine)
        || here.is_none() && kept.held.is_some()
    {
        return;
    }
    // (Also one an area of the wilderness let go of this tick.)
    let taken = world.take_escortee(id);
    let wild = |place: (SiteId, u32)| place.0 == SiteId::Wilderness;
    let from_wild = taken.is_some() && found.is_none_or(wild);
    let mob = taken.or_else(|| kept.held.take());
    let cell = here.map_or((0, 0), |(_, spot)| spot.cell());
    let mut mob = mob.unwrap_or_else(|| made(world, kept, at, cell));
    // The cell it was told to stay on or guard is another level's: it keeps to
    // where it is put. The wilderness's areas share their cells.
    if !(from_wild && here.is_some_and(|(mine, _)| wild(mine)))
        && let Some(tie) = mob.companion_mut()
    {
        tie.stay = None;
    }
    kept.held = match here {
        None => Some(mob),
        Some((mine, spot)) => {
            let theirs = people.iter().filter(|(place, _)| *place == mine);
            let cells: Vec<_> = theirs.map(|&(_, cell)| cell).collect();
            world.put_beside(mine, mob, spot, &cells)
        }
    };
}

/// A companion made again from its save, standing at `cell`, its food
/// foraged near world map point `at`; knocked out if it was. Its gear, once
/// rolled, is its own from then on (saved).
pub(super) fn made(world: &ServerWorld, kept: &mut Kept, at: (i64, i64), cell: (i64, i64)) -> Mob {
    let save = &kept.save;
    let body = CompanionBody {
        kind: save.creature,
        gender: save.gender,
        seed: save.seed,
        quality: save.quality,
        job: save.companion.job,
    };
    let owner = save.companion.owner.0;
    let (kind, name) = (save.companion.kind, save.companion.name.clone());
    let mut tie = Tie::new(owner, kind, name, save.companion.stance);
    // A hireling's sheet, rolled once and kept (companions' home plan PR 4).
    if kind == CompanionKind::Hireling && kept.save.skills.is_none() {
        let id = (save.companion.id, owner);
        kept.save.skills = Some(hireling_sheet(&world.populations.5, id, body));
    }
    // Its spellbook, written once from its rolled spells (PR 5).
    if kind == CompanionKind::Hireling && kept.save.spellbook.is_none() {
        let id = (kept.save.companion.id, owner);
        kept.save.spellbook = Some(hireling_book(&world.populations.5, id, body));
    }
    let save = &kept.save;
    tie.skills = save.skills.clone();
    tie.spellbook = save.spellbook.clone();
    let gear = save.gear.clone();
    let mut mob = companion_mob(world, (save.companion.id, at), body, (tie, gear), cell);
    // One tamed keeps the looks it had.
    if let Some(looks) = &save.looks {
        mob.appearance = looks.clone();
    }
    if save.out {
        mob.lay_out(world.action_clock.ticks());
    }
    if kept.save.gear.is_none() {
        kept.save.gear = mob.companion().and_then(|tie| tie.gear.clone());
    }
    mob
}
