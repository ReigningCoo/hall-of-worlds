//! Territorial mobs: they keep strangers out of the ground round their home,
//! standing between them and it, and turn on anyone who comes in (what they
//! choose to do is `choice`'s; here their ground, trespasses and where to stand).

use shared::behaviour::Behaviours;
use shared::creature::Temper;
use shared::dungeon::{Level, line_is_clear};
use shared::movement::mob_can_stand_by;
use shared::sheet::Feeling;

use super::nearest_free::nearest_free_by;
use super::{Mob, Spot, Taken, cells_apart};

/// How far round its home a territorial mob counts as its own, in cells.
pub(super) const TERRITORY: i64 = 6;
/// How far from its home someone it is angry with may get before it gives up
/// chasing them and goes back to guarding, in cells. From home rather than from
/// the mob, as someone no faster than it could never get further from it.
pub(super) const LEASH: i64 = 8;

/// How far from its home a mob that keeps its lair (`BehaviourDef::keeps_lair`)
/// chases anyone, in cells: past it, it gives up and goes back.
pub(super) const LAIR_LEASH: i64 = 16;

/// How far from its home a mob chases those who aren't its prey, if there is a
/// limit.
pub(super) fn chase_leash(mob: &Mob) -> Option<i64> {
    if is_territorial(mob) {
        return Some(LEASH);
    }
    let keeps = Behaviours::built_in_ref().of(mob.kind).keeps_lair;
    (keeps && !mob.is_guard() && !mob.peaceful() && mob.companion.is_none()).then_some(LAIR_LEASH)
}

pub(super) fn is_territorial(mob: &Mob) -> bool {
    // Someone escorted keeps no territory: it follows its quester; nor do
    // the inn's folk, nor a companion.
    mob.temper() == Temper::Territorial && !mob.peaceful() && mob.companion.is_none()
}

/// Remembers anyone it can see inside its territory, unless it likes them, and
/// lets go of old trespasses. A trespass makes it angry for a while.
pub(super) fn mind_territory(mob: &mut Mob, level: &Level, spots: &[Spot], tick: u64) {
    mob.memory.forget_old(tick);
    if !is_territorial(mob) {
        return;
    }
    let sees_within = mob.kind.senses().sight_range();
    for spot in spots {
        let Some(character) = spot.character else {
            continue;
        };
        let inside = cells_apart(spot.position, mob.home) <= TERRITORY;
        let seen = cells_apart(spot.position, mob.position) <= sees_within
            && line_is_clear(level, mob.position, spot.position);
        if inside && seen && mob.feeling(spot.kind, Some(&character)) != Feeling::Friendly {
            mob.memory.remember_trespass(character, tick);
        }
    }
}

/// The cell a guard stands on against someone: its `guard_spot`, or the nearest
/// free cell to it if that can't be stood on or someone else is there. Its own cell
/// counts as free: otherwise, beside a spot it can't have, it would go back and
/// forth between two cells, each looking taken while it stood on it.
pub(super) fn guard_cell(
    level: &Level,
    mob: &Mob,
    intruder: (i64, i64),
    taken: &Taken,
) -> (i64, i64) {
    let spot = guard_spot(mob.home, intruder);
    let others = |cell: (i64, i64)| cell != mob.position && taken.contains(&cell);
    let footing = mob.mover().1;
    if mob_can_stand_by(level, footing, spot.0, spot.1) && !others(spot) {
        return spot;
    }
    nearest_free_by(level, footing, spot, others).unwrap_or(mob.home)
}

/// Where to stand against someone: between them and home, at the territory's edge,
/// or nearer home if they are nearer.
pub(super) fn guard_spot(home: (i64, i64), intruder: (i64, i64)) -> (i64, i64) {
    let (dx, dy) = (intruder.0 - home.0, intruder.1 - home.1);
    let apart = dx.abs().max(dy.abs());
    if apart == 0 {
        return home;
    }
    let out = TERRITORY.min(apart - 1).max(0);
    (home.0 + dx * out / apart, home.1 + dy * out / apart)
}
