//! An archer's turn against an enemy: stepping back from one too near,
//! beginning a shot at one in range with nothing in the way, or leaving it
//! to walk nearer. Out of ammunition or cornered it draws its sidearm, and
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
use super::super::{Mob, Spot, Taken, cells_apart};
use super::step_back::step_back;
use super::swap::{draw_turn, swap_back_turn};
use crate::combat::{Act, Pending, ticks_for};

/// Nearer than this many cells, an archer steps back rather than shoots.
pub(in super::super) const TOO_NEAR: i64 = 2;
/// It shoots at nobody further than this many cells, however far it could.
pub(in super::super) const FURTHEST: i64 = 16;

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
        return swap_back_turn(mob, apart);
    }
    if !archery.ready() {
        return draw_turn(mob, true);
    }
    if apart <= TOO_NEAR {
        return step_back(mob, level, spot.position, taken).or_else(|| draw_turn(mob, false));
    }
    let archery = mob.archery.as_ref()?;
    let me = Body::on(relief, mob.spot, mob.size());
    let them = Body::on(relief, spot.at, spot.kind.def().size);
    let strength = mob.spells.attributes().unwrap_or(&mob.attributes).strength;
    let held = archery.held()?;
    let quiver = archery.quiver.as_ref()?;
    let loosed = loose(&held, quiver.ammo.ammo(), strength)?;
    let range = loosed.launch.range().min(loosed.cap.unwrap_or(u64::MAX));
    let range = range.min((FURTHEST * CELL_SPAN) as u64);
    if me.at.distance(them.at) > range || !clear_shot(level, me.at, them.at) {
        return None;
    }
    // Mobs have no skills yet: aimed and reloaded as by someone unskilled.
    let timing = shot_timing(&held, strength, 0, Some(quiver.from), &[]);
    let lands_in = ticks_for(timing.wind_up(), mob.speed);
    mob.fight.pending = Some(Pending {
        target: after,
        act: Act::Shoot,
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
