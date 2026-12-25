//! An archer's turn against an enemy: stepping back from one too near, and
//! between shots from one inside the range it keeps (`keep_range`, mob
//! combat abilities plan PR 2), beginning a shot at one in range with
//! nothing in the way, or leaving it to walk nearer. Out of ammunition or cornered it draws its sidearm, and
//! with that in hand swaps back once it has room and ammunition (`swap`);
//! with neither it fights hand to hand with what it holds.

use shared::ability::Ability;
use shared::combat::Body;
use shared::dungeon::Level;
use shared::id::Id;
use shared::ranged::{clear_shot, loose, shot_timing};
use shared::relief::Relief;
use shared::spot::CELL_SPAN;

use super::super::fight::MobBlow;
use super::super::think::Intention;
use super::super::{Mob, Spot, Taken, cells_apart};
use super::Archery;
use super::step_back::step_back;
use super::swap::{draw_turn, swap_back_turn};
use crate::combat::{Act, Pending, ticks_for};

/// Nearer than this many cells, an archer steps back rather than shoots.
pub(in super::super) const TOO_NEAR: i64 = 2;
/// It shoots at nobody further than this many cells, however far it could.
pub(in super::super) const FURTHEST: i64 = 16;
/// It keeps at least this many cells from an enemy, if it can.
const KEEP_AT_LEAST: i64 = 4;
/// And at most this many, however far it shoots.
const KEEP_AT_MOST: i64 = FURTHEST / 2;

/// How far `archery` shoots in units, by `strength`, no further than
/// `FURTHEST`: `None` with nothing to shoot.
fn shot_range(archery: &Archery, strength: u16) -> Option<u64> {
    let held = archery.held()?;
    let quiver = archery.quiver.as_ref()?;
    let loosed = loose(&held, quiver.ammo.ammo(), strength)?;
    let range = loosed.launch.range().min(loosed.cap.unwrap_or(u64::MAX));
    Some(range.min((FURTHEST * CELL_SPAN) as u64))
}

/// How many cells an archer shooting `range` units keeps from an enemy: a
/// third of it, between `KEEP_AT_LEAST` and `KEEP_AT_MOST`.
pub(in super::super) fn keep_range(range: u64) -> i64 {
    (range as i64 / CELL_SPAN / 3).clamp(KEEP_AT_LEAST, KEEP_AT_MOST)
}

/// What `mob`, going after `after`, does with what it shoots: what it cost,
/// or `None` to walk nearer or fight as any mob (out of range or sight, or
/// with nothing to shoot and no sidearm to draw). `taken` is where everyone
/// stands.
pub(in super::super) fn archer_turn(
    mob: &mut Mob,
    (level, relief): (&Level, Option<&Relief>),
    spots: &[Spot],
    (tick, taken): (u64, &Taken),
    after: Id,
    blows: &mut Vec<MobBlow>,
) -> Option<u32> {
    let spot = spots.iter().find(|spot| spot.id == after)?;
    let apart = cells_apart(mob.position, spot.position);
    let archery = mob.archery.as_ref()?;
    if !archery.in_hand {
        let cost = swap_back_turn(mob, apart);
        return swapping(mob, cost);
    }
    if !archery.ready() {
        let cost = draw_turn(mob, true);
        return swapping(mob, cost);
    }
    let me = Body::on(relief, mob.spot, mob.size());
    let them = Body::on(relief, spot.at, spot.kind.def().size);
    let strength = mob.spells.attributes().unwrap_or(&mob.attributes).strength;
    // A hireling by its script and not holding (PR 12): any other mob does.
    let keeps = mob.keeps_range();
    if apart <= TOO_NEAR {
        if keeps && let Some(cost) = step_back(mob, level, spot.position, taken) {
            mob.acts(Intention::BackOff);
            return Some(cost);
        }
        let cost = draw_turn(mob, false);
        return swapping(mob, cost);
    }
    let range = shot_range(archery, strength)?;
    // Inside its range, it backs off between shots, never twice running.
    let stepped = std::mem::take(&mut mob.archery.as_mut()?.stepped);
    if keeps
        && apart < keep_range(range)
        && !stepped
        && let Some(cost) = step_back(mob, level, spot.position, taken)
    {
        mob.archery.as_mut()?.stepped = true;
        mob.acts(Intention::KeepRange);
        return Some(cost);
    }
    let archery = mob.archery.as_ref()?;
    let held = archery.held()?;
    let quiver = archery.quiver.as_ref()?;
    if me.at.distance(them.at) > range || !clear_shot(level, me.at, them.at) {
        return None;
    }
    // Mobs have no skills yet: aimed and reloaded as by someone unskilled.
    let timing = shot_timing(&held, strength, 0, Some(quiver.from), &[]);
    let lands_in = ticks_for(timing.wind_up(), mob.speed);
    let with = held.item.id;
    mob.acts(Intention::KeepRange);
    mob.fight.pending = Some(Pending {
        target: after,
        act: Act::Shoot(with),
        lands_at: tick + lands_in,
    });
    // Whatever a player does to it now is self-defence.
    if let Some(character) = spot.character {
        mob.memory.remember_attacking(character);
    }
    blows.push(MobBlow::Started {
        mob: mob.id,
        target: after,
        ability: Ability::RangedAttack,
        lands_in: lands_in as u32,
        ready_in: ticks_for(timing.cost(), mob.speed) as u32,
    });
    Some(timing.cost())
}

/// A swap between what it shoots with and its sidearm, if `cost` is one.
fn swapping(mob: &mut Mob, cost: Option<u32>) -> Option<u32> {
    if cost.is_some() {
        mob.acts(Intention::SwapWeapon);
    }
    cost
}
