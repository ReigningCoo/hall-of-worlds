//! `Kept`: a level's mobs as they stood at the start of the tick, as a caster
//! sees them: who they are, where, how hurt, and whether an enemy's spell
//! lies on them, for healing, warding and dispelling its friends.

use shared::behaviour::Member;
use shared::bonus::Source;
use shared::creature::Size;
use shared::id::Id;
use shared::spell::{Aim, Outcome};
use shared::spot::Spot;

use super::super::super::Mob;
use super::super::hurt;

/// One mob on the level, as it stood.
#[derive(Clone, Copy, Debug)]
pub(in crate::entities) struct Kept {
    pub id: Id,
    pub member: Member,
    pub position: (i64, i64),
    pub spot: Spot,
    pub size: Size,
    /// The share of its Health lost, 0 to 100.
    pub hurt: i32,
    /// A harmful spell lies on it, which only an enemy lays.
    pub cursed: bool,
}

/// Every mob in `mobs` as it stands at `tick`.
pub(in crate::entities) fn kept_of(mobs: &[Mob], tick: u64) -> Vec<Kept> {
    (mobs.iter())
        .map(|mob| Kept {
            id: mob.id,
            member: mob.member(),
            position: mob.position,
            spot: mob.spot,
            size: mob.size(),
            hurt: hurt(mob, tick),
            cursed: cursed(mob),
        })
        .collect()
}

/// Whether a harmful spell lies on `mob`.
pub(super) fn cursed(mob: &Mob) -> bool {
    (mob.spells.effects().iter()).any(|effect| match effect.source {
        Source::Spell(part) => Outcome::Part(part).aim() == Aim::Harmful,
        _ => false,
    })
}
