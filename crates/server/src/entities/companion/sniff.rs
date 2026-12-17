//! A pet sniffing about (Search, and Scout while out; companions plan PR 9),
//! once a second: where it is and how keen its nose, for `companions`'
//! `sniff.rs` to roll for traps and secret doors near it as its owner's
//! searching does, and the nearest creature it smells that its owner can't
//! see, told once each.

use shared::companion::{Compass, Trick};
use shared::creature::CreatureKind;
use shared::id::Id;

use super::super::{Mob, cells_apart};
use crate::ServerWorld;
use crate::storage::SiteId;

/// How far a pet's nose reaches for creatures, in cells (Claude).
pub(crate) const NOSE_REACH: i64 = 16;
/// Creatures nearer its owner than this aren't told of: they see them
/// (Claude, rather than working out their sight).
const OWNER_SEES: i64 = 8;

/// What a pet sniffing found this second.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sniffed {
    /// Its cell on its level.
    pub(crate) at: (i64, i64),
    /// Its Perception, doubled for its nose.
    pub(crate) nose: u16,
    /// A creature it smells that its owner doesn't see, newly: its kind, the
    /// way from its owner and how far.
    pub(crate) smelled: Option<(CreatureKind, Compass, u16)>,
}

impl Mob {
    /// Its Intellect now (a Blessing's or Weakness's counted): how many
    /// tricks it can learn and how fast (`companions`' `training.rs`).
    pub(crate) fn intellect(&self) -> u16 {
        self.spells
            .attributes()
            .unwrap_or(&self.attributes)
            .intellect
    }
}

impl ServerWorld {
    /// Companion `id` on level `place`, if it is sniffing about now (Search,
    /// or Scout while out, and up), with its owner at `owner`.
    pub(crate) fn companion_sniff(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        owner: Option<(i64, i64)>,
    ) -> Option<Sniffed> {
        let population = self.populations.0.get_mut(&place)?;
        let index = population.mobs.iter().position(|mob| mob.id == id)?;
        let (at, nose, tie) = {
            let mob = &population.mobs[index];
            let tie = mob.companion.as_ref()?;
            let attributes = mob.spells.attributes().unwrap_or(&mob.attributes);
            (mob.position, attributes.perception.saturating_mul(2), tie)
        };
        let scouting = (tie.tricks.scout.as_ref()).is_some_and(|scout| !scout.back);
        let sniffing = match tie.trick {
            Some(Trick::Search) => true,
            Some(Trick::Scout) => scouting,
            _ => false,
        };
        if tie.out || tie.kept || !sniffing {
            return None;
        }
        let from = owner.unwrap_or(at);
        let new = |id: Id| !tie.tricks.smelled.contains(&id) && !tie.sides_with(id);
        let smelled = (population.mobs.iter())
            .filter(|other| other.companion.is_none() && !other.penned && !other.peaceful())
            .filter(|other| new(other.id) && cells_apart(other.position, at) <= NOSE_REACH)
            .filter(|other| cells_apart(other.position, from) > OWNER_SEES)
            .min_by_key(|other| (cells_apart(other.position, at), other.id))
            .map(|other| (other.id, other.kind, other.position));
        let smelled = smelled.and_then(|(other, kind, there)| {
            let tie = population.mobs[index].companion.as_mut()?;
            tie.tricks.smelled.push(other);
            let way = Compass::of(there.0 - from.0, there.1 - from.1)?;
            let cells = cells_apart(there, from).clamp(0, i64::from(u16::MAX)) as u16;
            Some((kind, way, cells))
        });
        Some(Sniffed { at, nose, smelled })
    }
}
