//! `Facts`: what a mob makes of those about it as it thinks, gathered once a
//! think from what the tick already holds (`Around`).

use shared::behaviour::Relation;
use shared::dungeon::line_is_clear;
use shared::id::Id;

use super::super::alert::in_view;
use super::super::choice::Seen;
use super::super::cornered::is_cornered;
use super::super::think::Around;
use super::super::{Mob, Taken, cells_apart};
use crate::combat::health_left;

/// Kin and allies within this many cells count for spread, hurt and spells.
const FRIENDS_WITHIN: i64 = 10;
/// A friend with less than this much Health left (per mille) is hurt.
const HURT_BELOW: u16 = 500;

/// How one mob on the level is, gathered once a tick (`wellbeing_of`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wellbeing {
    pub id: Id,
    /// Health left, per mille.
    pub health: u16,
    /// A spell's effect lies on it.
    pub spelled: bool,
}

/// How every mob in `mobs` is at `tick`.
pub(crate) fn wellbeing_of(mobs: &[Mob], tick: u64) -> Vec<Wellbeing> {
    (mobs.iter())
        .map(|mob| Wellbeing {
            id: mob.id,
            health: health_left(&mob.vitals, mob.limits(), tick),
            spelled: !mob.spells.effects().is_empty(),
        })
        .collect()
}

/// What a mob makes of those about it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Facts {
    /// Enemies in view.
    pub enemies: i32,
    /// Kin and allies in sight (`friends_seen`'s rule).
    pub friends: i32,
    /// How many cells off the nearest enemy in view is.
    pub nearest_enemy: Option<i64>,
    /// The mean distance of its kin and allies near, in cells.
    pub spread: i64,
    /// No way left to step back from its nearest enemy.
    pub cornered: bool,
    /// A friend near is badly hurt.
    pub hurt_friend: bool,
    /// A friend near has a spell lying on it.
    pub spelled_friend: bool,
}

impl Facts {
    /// What `mob` makes of those `around` it.
    pub(in crate::entities) fn of(mob: &Mob, around: &Around) -> Self {
        let mut facts = Self::default();
        let mut nearest: Option<(i64, (i64, i64))> = None;
        let in_sight = (around.creatures.iter())
            .filter(|spot| spot.id != mob.id && in_view(mob, around.level, spot));
        for spot in in_sight {
            let seen = Seen::of(mob, spot, false);
            if seen.enemy {
                facts.enemies += 1;
                if nearest.is_none_or(|(apart, _)| seen.apart < apart) {
                    nearest = Some((seen.apart, spot.position));
                }
            }
        }
        let me = mob.member();
        let sight = mob.kind.senses().sight_range();
        let (mut apart_sum, mut near) = (0, 0);
        for other in around.others.iter().filter(|other| other.id != mob.id) {
            let relation = around.behaviours.relation(me, other.member);
            if !matches!(relation, Relation::Kin | Relation::Ally) {
                continue;
            }
            let apart = cells_apart(other.position, mob.position);
            if apart <= sight && line_is_clear(around.level, mob.position, other.position) {
                facts.friends += 1;
            }
            if apart > FRIENDS_WITHIN {
                continue;
            }
            (apart_sum, near) = (apart_sum + apart, near + 1);
            let well = around.wellbeing.iter().find(|one| one.id == other.id);
            facts.hurt_friend |= well.is_some_and(|one| one.health < HURT_BELOW);
            facts.spelled_friend |= well.is_some_and(|one| one.spelled);
        }
        facts.spread = if near > 0 { apart_sum / near } else { 0 };
        facts.nearest_enemy = nearest.map(|(apart, _)| apart);
        facts.cornered = nearest.is_some_and(|(apart, from)| {
            let taken: Taken = (around.creatures.iter())
                .filter(|spot| spot.id != mob.id)
                .map(|spot| spot.position)
                .collect();
            apart <= 2 && is_cornered(mob, around.level, from, &taken)
        });
        facts
    }
}
