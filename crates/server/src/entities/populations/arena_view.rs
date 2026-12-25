//! What the arena (`crate::arena`, mob combat abilities plan PR 10) does to a
//! level's mobs and sees of them: clearing a level, putting mobs on it in
//! bands, setting the brains they think with, and what each is at every tick.

use std::sync::Arc;

use shared::behaviour::{Band, Behaviours, Caste, Member};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::id::Id;
use shared::item::Quality;
use shared::mob::{BossRank, InHive, Spawn, spawn_in_band};
use shared::protocol::CharacterId;
use shared::rng::Seed;
use shared::sheet::{Feeling, Trait};

use super::super::brain::wellbeing_of;
use super::super::{Doing, Mob, dressed};
use crate::ServerWorld;
use crate::storage::SiteId;

// What else the arena needs of mobs' brains, from here.
pub(crate) use super::super::brain::{BrainFile, Brains, HIDDEN, INPUTS, Net, OUTPUTS};
pub(crate) use super::super::colony::{
    COLONY_HIDDEN, COLONY_INPUTS, COLONY_OUTPUTS, colony_net_fits,
};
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
    /// Its caste and its colony's goal (`colony::Goal::name`), in a hive.
    pub hive: Option<(Caste, Option<&'static str>)>,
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
            hive: (mob.hive).map(|member| {
                let goal = mob.think.orders.map(|orders| orders.goal.name());
                (member.caste, goal)
            }),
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
    /// Its hive, caste and breed, for a hive's member (`sting` is taken
    /// from the breed).
    pub hive: Option<InHive>,
    /// A boss of this tier, if it is one.
    pub boss: Option<Quality>,
}

/// Puts `new` on `place` with the gear its kind rolls from its id, at rest:
/// `false` if nothing could stand there or be rolled.
pub(crate) fn add_arena_mob(world: &mut ServerWorld, place: (SiteId, u32), new: ArenaMob) -> bool {
    let made_at = world.made_now();
    let behaviours = world.populations.1.clone();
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
    let seed: Seed = new.id.seed().derive("arena mob");
    let member = Member {
        kind: new.kind,
        band: new.band,
    };
    // Rolled in its band, for a placed band's own gear (bandits).
    let mut spawn = spawn_in_band(seed, member, 0, (x, y));
    if let Some(hive) = new.hive {
        into_hive(&mut spawn, hive, &behaviours);
    }
    if let Some(tier) = new.boss {
        spawn.make_boss(BossRank::Silver, tier);
    }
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

/// `spawn` made a member of `hive` as a hive's own are (`mob::hive_spawns`):
/// female, its caste's attributes and look, its breed's colour and sting.
fn into_hive(spawn: &mut Spawn, mut hive: InHive, behaviours: &Behaviours) {
    let def = behaviours.of(spawn.kind);
    let breed = def.breeds.get(usize::from(hive.breed));
    hive.sting = breed.is_some_and(|breed| breed.sting);
    spawn.gender = Gender::Female;
    spawn.attributes = hive.caste.attributes(&spawn.attributes);
    hive.caste.show_on(&mut spawn.appearance);
    let colours = Trait::CoatColour.choices_for(spawn.kind);
    let colour = breed.and_then(|breed| colours.iter().position(|c| c.name == breed.colour));
    if let Some(colour) = colour {
        spawn.appearance.0.insert(Trait::CoatColour, colour as u8);
    }
    spawn.hive = Some(hive);
}
