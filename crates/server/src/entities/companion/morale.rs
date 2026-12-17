//! What happens to a hireling in a fight that moves its morale (companions
//! plan PR 11), noted on its tie for `crate::companions` to take each tick
//! (`ServerWorld::take_morale_events`): knocked out, with the share of its
//! Health it lost in that fight and whether its owner was fighting; a battle
//! won, once a fight it took part in has been over a while and it is still
//! up. Its morale feeds its courage in the scorer (`courage`).

use shared::companion::morale_rules::courage_with;
use shared::id::Id;
use shared::vitals::Points;

use super::super::Mob;
use crate::ServerWorld;
use crate::storage::SiteId;

/// How long after its last enemy a fight counts as over, in action ticks
/// (Claude: 10 s).
const FIGHT_OVER_TICKS: u64 = 10 * 20;

/// What moved a companion's morale, as `crate::companions` applies it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MoraleEvent {
    /// Knocked out, having lost `harm_per_mille` of its most Health in this
    /// fight; whether its owner had harmed anyone in the last few seconds.
    KnockedOut {
        harm_per_mille: u32,
        owner_fighting: bool,
    },
    /// A fight it took part in is over and it is still standing.
    BattleWon,
}

/// The fight a companion is in, if any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FightNote {
    /// Harm it has taken in it.
    harm: Points,
    /// It has fought or been harmed.
    took_part: bool,
    /// The tick it last had a foe.
    last_foe: u64,
}

impl Mob {
    /// A companion was harmed: noted against this fight.
    pub(in crate::entities) fn note_fight_harm(&mut self, harm: Points, tick: u64) {
        let Some(tie) = self.companion.as_mut() else {
            return;
        };
        tie.fight.harm = tie.fight.harm.plus(harm);
        tie.fight.took_part = true;
        tie.fight.last_foe = tick;
    }

    /// A companion was knocked out: its morale event, from the harm taken
    /// in this fight against its most Health, and the fight forgotten.
    pub(in crate::entities) fn note_knocked_out(&mut self) {
        let most = self.limits().health.max(1);
        let Some(tie) = self.companion.as_mut() else {
            return;
        };
        let harm_per_mille = tie.fight.harm.milli() / most;
        tie.events.push(MoraleEvent::KnockedOut {
            harm_per_mille,
            owner_fighting: tie.owner_fighting,
        });
        tie.fight = FightNote::default();
    }

    /// A hireling's courage with its morale; anyone else's as it is.
    /// A hireling's script shifts it first (PR 12).
    pub(in crate::entities) fn courage(&self, courage: u8) -> u8 {
        let courage = self
            .script_def()
            .map_or(courage, |def| def.courage_with(courage));
        match self.companion.as_ref().and_then(|tie| tie.morale) {
            Some(morale) => courage_with(courage, morale),
            None => courage,
        }
    }
}

/// Each think: a companion with foes takes part in a fight; one whose fight
/// has been over `FIGHT_OVER_TICKS` while it stood has won it.
pub(super) fn note_fight(mob: &mut Mob, tick: u64) {
    let fighting = !mob.foes.fights.is_empty();
    let Some(tie) = mob.companion.as_mut() else {
        return;
    };
    if fighting {
        tie.fight.took_part = true;
        tie.fight.last_foe = tick;
    } else if tie.fight.took_part && tick.saturating_sub(tie.fight.last_foe) > FIGHT_OVER_TICKS {
        if !tie.out {
            tie.events.push(MoraleEvent::BattleWon);
        }
        tie.fight = FightNote::default();
    }
}

impl ServerWorld {
    /// What has moved companion `id`'s morale on level `place` since last
    /// asked.
    pub(crate) fn take_morale_events(&mut self, place: (SiteId, u32), id: Id) -> Vec<MoraleEvent> {
        let population = self.populations.0.get_mut(&place);
        let mob = population.and_then(|p| p.mobs.iter_mut().find(|mob| mob.id == id));
        mob.and_then(|mob| mob.companion.as_mut())
            .map(|tie| std::mem::take(&mut tie.events))
            .unwrap_or_default()
    }
}
