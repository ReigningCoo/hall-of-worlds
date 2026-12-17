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

/// The share of their Health each player playing has lost, 0 to 100: a
/// hireling healing its side heals them too (companions plan PR 12).
pub(in crate::entities) fn players_hurt(
    clients: &[crate::connections::Client],
    tick: u64,
) -> Vec<(Id, i32)> {
    (clients.iter())
        .filter(|client| client.phase == crate::connections::Phase::Playing)
        .map(|client| {
            let limits = client.limits(tick);
            let left = i32::from(crate::combat::health_left(
                &client.sheet.vitals,
                limits,
                tick,
            ));
            (client.entity_id(), (1000 - left).clamp(0, 1000) / 10)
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
