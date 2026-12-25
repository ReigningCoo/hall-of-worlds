//! A wild animal being tamed (companions plan PR 8, `shared::companion::tame`):
//! what the check needs of it, and what comes of it. Tamed, the mob becomes
//! its tamer's pet where it stands, what it carried laid there and its spawn
//! forgotten by its site as if it had died; scared, it runs from them;
//! angered, it turns on them.

use shared::creature::CreatureKind;
use shared::creature::Temper;
use shared::gender::Gender;
use shared::id::Id;
use shared::item::Inventory;
use shared::livestock::{Stage, stage_of};
use shared::protocol::CharacterId;
use shared::sheet::Appearance;
use shared::sheet::Feeling;

use super::super::desire::ground_index;
use super::super::made::ESCORT_NUMBER;
use super::super::think::Wake;
use super::super::{Doing, forget_spawn::forget_spawn};
use super::Tie;
use super::made::owners_band;
use crate::ServerWorld;
use crate::storage::SiteId;

/// What taming a mob is checked by, as it is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Wild {
    pub(crate) kind: CreatureKind,
    pub(crate) gender: Gender,
    pub(crate) appearance: Appearance,
    pub(crate) will: u16,
    pub(crate) temper: Temper,
    pub(crate) stage: Stage,
    /// Unaware of anyone, or at rest and not unfriendly to the tamer (or
    /// Calmed by a spell).
    pub(crate) calm: bool,
    /// Someone's companion, escortee or one of The Way Inn's folk already.
    pub(crate) owned: bool,
    /// A void creature, never to be tamed (`Mob::void`).
    pub(crate) void: bool,
}

/// What a mob is doing when it is at rest enough to be offered food.
fn at_ease(doing: Doing) -> bool {
    matches!(
        doing,
        Doing::Idle
            | Doing::Settling { .. }
            | Doing::GoingHome { .. }
            | Doing::Eating { .. }
            | Doing::Investigating { .. }
            | Doing::Taking { .. }
    )
}

impl ServerWorld {
    /// Mob `id` on level `place` as a tamer of `kind` playing `character`
    /// finds it.
    pub(crate) fn wild_animal(
        &self,
        place: (SiteId, u32),
        id: Id,
        (kind, character): (CreatureKind, CharacterId),
    ) -> Option<Wild> {
        let population = self.populations.0.get(&place)?;
        let mob = population.mobs.iter().find(|mob| mob.id == id)?;
        let minutes = self.minutes().max(0.0) as u64;
        let calmed = mob.spells.has(shared::spell::CALMED);
        let friendly = mob.feeling(kind, Some(&character)) != Feeling::Unfriendly;
        Some(Wild {
            kind: mob.kind,
            gender: mob.gender,
            appearance: mob.appearance.clone(),
            will: mob.attributes.will,
            temper: mob.temper(),
            stage: stage_of(mob.kind, mob.id, minutes),
            calm: mob.wariness.is_unaware() || calmed || (at_ease(mob.doing) && friendly),
            owned: mob.companion.is_some() || mob.peaceful(),
            void: mob.void,
        })
    }

    /// Makes mob `id` on level `place` a companion tied by `tie`, where it
    /// stands: its site forgets it, and it forgets everything it knew.
    /// Whether it was there.
    pub(crate) fn tame_in_place(&mut self, place: (SiteId, u32), id: Id, tie: Tie) -> bool {
        let Some(population) = self.populations.0.get(&place) else {
            return false;
        };
        let Some(wild) = population.mobs.iter().find(|mob| mob.id == id).cloned() else {
            return false;
        };
        if wild.companion.is_some() {
            return false;
        }
        let record = forget_spawn(self, place, &wild);
        // What it carried, and what was stuck in it, falls where it stands:
        // a pet carries only in its tack.
        let mut had = (record.gear).map_or_else(Vec::new, Inventory::spilled);
        had.extend(record.carried);
        if !had.is_empty() {
            let index = ground_index(place);
            let at = self.on_ground(place.0, wild.spot);
            let level = self.site_mut(place.0).levels.entry(index).or_default();
            crate::ground::drop_at(&mut level.ground, wild.size(), at, had);
        }
        let tick = self.action_clock.ticks();
        let fearless = self.populations.1.of(wild.kind).drives.courage >= 100;
        let Some(population) = self.populations.0.get_mut(&place) else {
            return false;
        };
        let Some(mob) = population.mobs.iter_mut().find(|mob| mob.id == id) else {
            return false;
        };
        mob.band = owners_band(tie.owner);
        // Nothing of its own yet, but it can wear tack (`companion_mob`).
        let gear = Inventory {
            creature: wild.kind,
            outfitted: true,
            size: (0, 0),
            ..Inventory::default()
        };
        mob.companion = Some(Tie {
            fearless,
            gear: Some(gear),
            gear_changed: true,
            ..tie
        });
        mob.number = ESCORT_NUMBER;
        mob.memory = Default::default();
        mob.doing = Doing::Idle;
        mob.target = None;
        mob.kept_in = None;
        mob.penned = false;
        // An ordinary one of its kind from now on, hurt as much as it was.
        let before = mob.limits();
        mob.boss = None;
        mob.vitals.rebase(before, mob.limits(), tick);
        mob.way_back.clear();
        mob.home = mob.position;
        true
    }

    /// A taming failed: mob `id` runs from the tamer `by`, or (`angered`)
    /// turns on them, so that fighting it back is self-defence.
    pub(crate) fn tame_failed(&mut self, place: (SiteId, u32), id: Id, by: Id, angered: bool) {
        let tick = self.action_clock.ticks();
        let Some(population) = self.populations.0.get_mut(&place) else {
            return;
        };
        let Some(mob) = population.mobs.iter_mut().find(|mob| mob.id == id) else {
            return;
        };
        let at_rest = mob.doing == Doing::Idle;
        mob.doing = match angered {
            true => {
                mob.memory.remember_band_harmed(CharacterId(by));
                mob.target = Some(by);
                Doing::Going {
                    after: by,
                    last_seen: mob.position,
                    gap: super::super::ATTACK_GAP,
                }
            }
            false => Doing::Fleeing {
                from: by,
                struck: false,
            },
        };
        mob.wake(Wake::Alarm);
        if at_rest {
            let due = mob.next_due(tick);
            population.due.insert((due, id));
        }
    }
}
