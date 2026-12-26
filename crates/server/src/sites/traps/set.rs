//! Setting a trap (traps plan PR 6, `Ability::SetTrap`, asked for as
//! `TrapAsk::Set`): a trap or trigger item carried, set within a cell of the
//! player where its piece goes (`Device::mounts`: the ground, a wall beside
//! a cell, a door, a chest) and no trap is yet, worked at for
//! `trap::work_ms`. Its quality is the lesser of the item's and Traps ›
//! Setting's (`set_quality`), a coatable device keeps its poison, an arrow
//! trap takes its arrows from what they carry (`SetTrap::load`), and it
//! catches only mobs and animals. Never in The Way Inn or a town; in the
//! wilderness only a snare or jaw trap on its own cells (never those of a
//! place set into it), to hunt small game
//! (`trap::hunts`, `hunting.rs`), keeping Survival › Hunting › Trapping; at most
//! `MOST_OWN_TRAPS` a character, each gone after `OWN_TRAP_SECONDS`
//! (`own.rs`). Linked after one of theirs (`link_after`), it goes off in its
//! sequence. Checked when asked and again when the work is done.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::dungeon::Cell;
use shared::furniture::Furniture;
use shared::id::Id;
use shared::item::Quality;
use shared::item_form::ItemForm;
use shared::protocol::{Landed, ServerMessage};
use shared::skill::SkillId;
use shared::trap::{
    Device, MOST_OWN_TRAPS, SET_PRACTICE, SETTING, SetRefused, SetTrap, Setter, TRAPPING, TrapAt,
    TrapLaid, TrapPiece, hunts, link_after, set_quality, work_ms,
};

use super::disarm::{landed, work_ticks};
use super::{TrapPlace, trap_mut, traps_on};
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::connections::Client;
use crate::ids::new_id;
use crate::sites::Visit;
use crate::storage::SiteId;

/// A trap to set, checked: the item carried, where (its level and the
/// site's own cells) and the trap it goes off after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SetOrder {
    pub(crate) place: TrapPlace,
    pub(crate) item: Id,
    pub(crate) at: TrapAt,
    pub(crate) after: Option<Id>,
}

/// Begins setting `item` at `at` (the visit's cells), after their trap
/// `after`: whether the client is still there, and what it cost.
pub(super) fn start_set(
    client: &mut Client,
    world: &mut ServerWorld,
    (item, at, after): (Id, TrapAt, Option<Id>),
) -> (bool, u32) {
    if !Ability::SetTrap.can_use(&client.inventory, &client.sheet) {
        return (true, 0);
    }
    let order = match check(client, world, (item, at, after)) {
        Ok((order, _)) => order,
        Err(refused) => {
            debug!("Not setting {item:?}: {refused:?}");
            return (landed(client, Landed::TrapSet(Err(refused))), 0);
        }
    };
    let Some((_, piece)) = carried_piece(client, item) else {
        return (true, 0);
    };
    let lands_in = work_ticks(work_ms(piece));
    client.wind_up(Pending {
        target: client.entity_id(),
        act: Act::SetTrap(order),
        lands_at: world.action_clock.ticks() + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::SetTrap,
        target: None,
        lands_in: lands_in as u32,
        ready_in: lands_in as u32,
    });
    (
        stayed,
        (lands_in * u64::from(client.speed)).min(u64::from(u32::MAX)) as u32,
    )
}

/// The work is done: the trap is set, if it still may be. `false` if the
/// client has gone.
pub(crate) fn land_set(client: &mut Client, world: &mut ServerWorld, order: SetOrder) -> bool {
    let Some(visit) = client.visit.as_ref() else {
        return true;
    };
    let Some(at) = visit_at(visit, order.place, order.at) else {
        return landed(client, Landed::TrapSet(Err(SetRefused::NotHere)));
    };
    let checked = check(client, world, (order.item, at, order.after));
    let (order, piece, quality) = match checked {
        Ok((again, piece)) if again == order => (order, piece, quality_of(client, order.item)),
        Ok(_) => return landed(client, Landed::TrapSet(Err(SetRefused::NotHere))),
        Err(refused) => return landed(client, Landed::TrapSet(Err(refused))),
    };
    let Some(item) = client.inventory.take_one(order.item, &mut new_id) else {
        return landed(client, Landed::TrapSet(Err(SetRefused::NotCarried)));
    };
    let now = crate::quests::unix_now().max(0) as u64;
    let mut trap = SetTrap::own(new_id(), piece, order.at, quality, client.entity_id(), now);
    trap.coating = item.coating.filter(|_| coatable(piece));
    let trapping = SkillId::find(TRAPPING).map_or(0, |s| client.sheet.skills.percent(s));
    trap.trapping = trapping.min(100) as u8;
    if takes_arrows(piece) {
        trap.load(client.inventory.take_arrows_to_load(&mut new_id));
    }
    let levels = &mut world.site_mut(order.place.site).levels;
    let traps = levels
        .entry(order.place.index)
        .or_default()
        .traps
        .get_or_insert_default();
    traps.push(trap.clone());
    if let Some(after) = order
        .after
        .and_then(|after| trap_mut(world, order.place, after))
    {
        after.links.next.push(trap.id);
    }
    client.keep_own_trap(order.place, trap.id, trap.expires.unwrap_or(now));
    client.learn_trap(order.place, &trap, true);
    practise(client, world);
    client.unsaved = true;
    // Lighter by the trap and its arrows.
    client.update_speed(world.action_clock.ticks());
    let laid = TrapLaid {
        quality,
        arrows: trap.arrows,
    };
    client.send_inventory() && landed(client, Landed::TrapSet(Ok(laid)))
}

/// Whether `item` may be set at `at` (the visit's cells) after `after`, and
/// what for.
fn check(
    client: &mut Client,
    world: &mut ServerWorld,
    (item, at, after): (Id, TrapAt, Option<Id>),
) -> Result<(SetOrder, TrapPiece), SetRefused> {
    let (_, piece) = carried_piece(client, item).ok_or(SetRefused::NotCarried)?;
    let visit = client.visit.as_ref().ok_or(SetRefused::NotHere)?;
    if !may_set_on(visit, piece) {
        return Err(SetRefused::NotHere);
    }
    let (px, py) = visit.position();
    let (x, y) = (i64::from(at.cell().0), i64::from(at.cell().1));
    if (x - px).abs().max((y - py).abs()) > 1 {
        return Err(SetRefused::TooFar);
    }
    if !piece.mounts().contains(&at.mount()) || !fits(visit, at) {
        return Err(SetRefused::WrongPlace);
    }
    let (place, cell) = visit.trap_cell((x, y)).ok_or(SetRefused::NotHere)?;
    if visit.is_wilderness() && place.site != SiteId::Wilderness {
        // The edge of a place set into the wilderness: its level keeps it,
        // where a trap may only be set from inside.
        return Err(SetRefused::NotHere);
    }
    let kept = kept_at(at, cell);
    let traps = traps_on(world, place).to_vec();
    let taken = |t: &SetTrap| t.at.cell() == cell && t.at.mount() == at.mount();
    if traps.iter().any(taken) {
        return Err(SetRefused::Taken);
    }
    if takes_arrows(piece) && !client.inventory.has_arrows_to_load() {
        return Err(SetRefused::NoArrows);
    }
    let now = crate::quests::unix_now().max(0) as u64;
    if client.own_traps_now(world, now) >= MOST_OWN_TRAPS {
        return Err(SetRefused::TooMany);
    }
    if let Some(after) = after {
        let mine = Setter::Character(client.entity_id());
        let first = (traps.iter().find(|t| t.id == after && t.setter == mine))
            .ok_or(SetRefused::NotYours)?;
        link_after(first, (cell, new_id()), &traps).map_err(SetRefused::Link)?;
    }
    let order = SetOrder {
        place,
        item,
        at: kept,
        after,
    };
    Ok((order, piece))
}

/// The trap or trigger item `item` they carry, and its piece.
fn carried_piece(client: &Client, item: Id) -> Option<(Quality, TrapPiece)> {
    let item = client.inventory.find(item)?;
    match &item.form {
        Some(ItemForm::Trap(form)) if form.piece.is_item() && item.kind == form.piece.kind() => {
            Some((item.quality.unwrap_or(Quality::Common), form.piece))
        }
        _ => None,
    }
}

/// The quality their trap from `item` is set at: the lesser of its own and
/// Traps › Setting's.
fn quality_of(client: &Client, item: Id) -> Quality {
    let own = carried_piece(client, item).map_or(Quality::Common, |(quality, _)| quality);
    let percent = SkillId::find(SETTING).map_or(0, |s| client.sheet.skills.percent(s));
    set_quality(own, percent)
}

/// Whether `piece` is loaded with arrows as it is set.
fn takes_arrows(piece: TrapPiece) -> bool {
    piece == TrapPiece::Device(Device::ArrowTrap)
}

/// Whether `piece` keeps a poison spread on it.
fn coatable(piece: TrapPiece) -> bool {
    matches!(piece, TrapPiece::Device(device) if device.coatable())
}

/// Whether `piece` may be set on this visit: on a site's level, never The
/// Way Inn's or a town's; in the wilderness only a hunting trap.
fn may_set_on(visit: &Visit, piece: TrapPiece) -> bool {
    let inn = matches!(
        visit.id(),
        SiteId::Inn | SiteId::InnInstance(_) | SiteId::InnLower(_) | SiteId::InnRoom(_)
    );
    let town = visit.poi().is_some_and(|poi| poi.kind.is_town());
    !inn && !town && (!visit.is_wilderness() || hunts(piece))
}

/// Whether there is something at `at` (the visit's cells) to set a trap on:
/// ground to walk on, a wall beside the cell, a door, a chest.
fn fits(visit: &Visit, at: TrapAt) -> bool {
    let level = visit.cells();
    let (x, y) = (i64::from(at.cell().0), i64::from(at.cell().1));
    match at {
        TrapAt::Cell { .. } => level.is_walkable(x, y),
        TrapAt::Wall { wall, .. } => {
            let (wx, wy) = (i64::from(wall.0), i64::from(wall.1));
            let beside = (wx - x).abs() + (wy - y).abs() == 1;
            beside && level.is_walkable(x, y) && level.cell(wx, wy).is_wall()
        }
        TrapAt::Door { .. } => level.cell(x, y) == Cell::Door,
        TrapAt::Chest { .. } => (level.furniture())
            .any(|piece| piece.at == (x, y) && matches!(piece.furniture, Furniture::Chest { .. })),
    }
}

/// `at` (the visit's cells) moved to the site's own, its cell being `cell`.
fn kept_at(at: TrapAt, (cx, cy): (i32, i32)) -> TrapAt {
    let (dx, dy) = (cx - at.cell().0, cy - at.cell().1);
    match at {
        TrapAt::Cell { .. } => TrapAt::Cell { x: cx, y: cy },
        TrapAt::Wall { wall, .. } => TrapAt::Wall {
            x: cx,
            y: cy,
            wall: (wall.0 + dx, wall.1 + dy),
        },
        TrapAt::Door { .. } => TrapAt::Door { x: cx, y: cy },
        TrapAt::Chest { .. } => TrapAt::Chest { x: cx, y: cy },
    }
}

/// `at` kept on `place` back in the visit's cells.
fn visit_at(visit: &Visit, place: TrapPlace, at: TrapAt) -> Option<TrapAt> {
    let (vx, vy) = visit.visit_cell(place, at.cell())?;
    let cell = (i32::try_from(vx).ok()?, i32::try_from(vy).ok()?);
    Some(kept_at(at, cell))
}

/// Traps › Setting practised by a trap set.
fn practise(client: &mut Client, world: &ServerWorld) {
    let Some(skill) = SkillId::find(SETTING) else {
        return;
    };
    client.practise_skill(skill, SET_PRACTICE, world.action_clock.ticks());
}
