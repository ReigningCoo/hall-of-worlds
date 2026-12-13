//! What the arena (`crate::arena`, mob combat abilities plan PR 10) does to a
//! level's mobs and sees of them: clearing a level, putting mobs on it in
//! bands, setting the brains they think with, and what each is at every tick.

use std::sync::Arc;

use shared::behaviour::Band;
use shared::creature::CreatureKind;
use shared::dungeon::{Cell, Level};
use shared::id::Id;
use shared::mob::chosen_spawns;
use shared::protocol::CharacterId;
use shared::rng::Seed;
use shared::sheet::Feeling;

use super::super::brain::wellbeing_of;
use super::super::{Doing, Mob, dressed};
use crate::ServerWorld;
use crate::storage::SiteId;

// What else the arena needs of mobs' brains, from here.
pub(crate) use super::super::brain::{BrainFile, Brains, HIDDEN, INPUTS, Net, OUTPUTS};
pub(crate) use super::super::think::Intention;

/// One mob as the arena sees it at a tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MobView {
    pub id: Id,
    pub kind: CreatureKind,
    pub band: u64,
    pub position: (i64, i64),
    /// Health left, per mille.
    pub health: u16,
    /// What its doing means (`Intention::of_doing`), if anything.
    pub doing: Option<Intention>,
    /// What it did in its last turn, if it has had one.
    pub acted: Option<Intention>,
    /// Who it has in its sights.
    pub target: Option<Id>,
    /// Which brain it thinks with, once it has thought.
    pub category: Option<&'static str>,
}

/// Every mob on `place` at `tick`, in the level's order.
pub(crate) fn mob_views(world: &ServerWorld, place: (SiteId, u32), tick: u64) -> Vec<MobView> {
    let Some(population) = world.populations.0.get(&place) else {
        return Vec::new();
    };
    let wellbeing = wellbeing_of(&population.mobs, tick);
    (population.mobs.iter().zip(wellbeing))
        .map(|(mob, well)| MobView {
            id: mob.id,
            kind: mob.kind,
            band: mob.band.0,
            position: mob.position,
            health: well.health,
            doing: Intention::of_doing(&mob.doing),
            acted: mob.think.acted,
            target: mob.target,
            category: mob.think.category().map(|category| category.name()),
        })
        .collect()
}

/// Takes every mob off `place`, so the arena starts with its own.
pub(crate) fn clear_mobs(world: &mut ServerWorld, place: (SiteId, u32)) {
    if let Some(population) = world.populations.0.get_mut(&place) {
        population.mobs.clear();
        population.due.clear();
    }
}

/// The brains every mob thinks with from now on (`None`: the built-in ones).
pub(crate) fn use_brains(world: &mut ServerWorld, brains: Option<Brains>) {
    world.populations.6 = brains.map(Arc::new);
}

/// A new mob for the arena.
pub(crate) struct ArenaMob {
    pub kind: CreatureKind,
    pub cell: (i64, i64),
    /// Its id: what its personality and cunning come from.
    pub id: Id,
    pub band: Band,
    /// Players it starts unfriendly to (the arena's bots).
    pub against: Vec<CharacterId>,
}

/// Puts `new` on `place` with the gear its kind rolls from its id, at rest:
/// `false` if nothing could stand there or be rolled.
pub(crate) fn add_arena_mob(world: &mut ServerWorld, place: (SiteId, u32), new: ArenaMob) -> bool {
    let made_at = world.made_now();
    let land = world.habitat_at((0, 0));
    let tick = world.action_clock.ticks();
    let Some(population) = world.populations.0.get_mut(&place) else {
        return false;
    };
    let (x, y) = new.cell;
    if !population.level.is_walkable(x, y) || population.mobs.iter().any(|m| m.position == new.cell)
    {
        return false;
    }
    // Rolled as a level's own, on a level of just that cell.
    let mut here = Level::new(x, y, 1, 1);
    here.set(x, y, Cell::Floor);
    let seed: Seed = new.id.seed().derive("arena mob");
    let Some(mut spawn) = chosen_spawns(seed, new.kind, 1, &here, &[]).pop() else {
        return false;
    };
    spawn.band = new.band;
    let carrying = dressed(
        spawn.kind,
        &spawn.attributes,
        &spawn.gear,
        spawn.coins,
        made_at,
        &land,
    );
    let mut mob = Mob::new(new.id, &spawn, &carrying, place.1);
    for character in new.against {
        mob.memory.set_standing(character, Feeling::Unfriendly);
    }
    mob.doing = Doing::Idle;
    population.add_mob(mob, tick);
    true
}
