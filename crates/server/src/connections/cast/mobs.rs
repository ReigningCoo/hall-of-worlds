//! Mobs casting spells (mob combat abilities plan PR 4): a spell begun by a
//! mob (`start_mob_cast`) is kept with its level's mobs (`MobCasts`), wound
//! up as a player's is (`spell::cast_wind_up` by its Magic), then run by the
//! same steps (`run.rs`'s pass) once every client has had its turn
//! (`run_mob_casts`). Everyone who sees the mob sees it cast
//! (`ServerWorld::acted`, `cast_news`). It stops when the mob leaves its
//! level, dies, or nobody is there to see it. Mobs choose to cast in their
//! turns (`entities::choice`'s cast, PR 5).

use std::collections::BTreeMap;

use bevy::prelude::*;
use shared::ability::Ability;
use shared::id::Id;
use shared::protocol::CastNews;
use shared::skill::Skills;
use shared::spell::{CAST_COST, Spell, beats, cast_wind_up, check, spell_cost};

use super::super::Client;
use super::Cast;
use super::caster::Caster;
use super::run::{PASSES, is_due, pass};
use crate::combat::ticks_for;
use crate::entities::{Acted, MobPlaces, mob_caster};
use crate::storage::SiteId;
use crate::{ServerWorld, ServerWorlds};

/// The spells mobs have under way in a world, by the mob's id.
#[derive(Debug, Default)]
pub(crate) struct MobCasts(BTreeMap<Id, MobCast>);

/// One mob's spell under way.
#[derive(Clone, Debug)]
struct MobCast {
    /// Its level (`Visit::population`'s key).
    place: (SiteId, u32),
    cast: Cast,
    /// What it casts with (`shared::grimoire::MobMagic::skills`).
    skills: Skills,
    /// Missiles launched so far, numbering the next.
    missiles: u32,
}

impl MobCasts {
    /// Whether the mob `id` has a spell under way.
    pub(crate) fn casting(&self, id: Id) -> bool {
        self.0.contains_key(&id)
    }

    /// The wilderness's live areas have changed: each spell goes on where its
    /// caster is now (`mobs`).
    pub(crate) fn follow(&mut self, mobs: &MobPlaces) {
        for (id, mob) in &mut self.0 {
            if let Some(&now) = mobs.get(id) {
                mob.place = now;
                mob.cast.place = Some(now);
            }
        }
    }

    /// Every mob with a spell under way.
    pub(crate) fn casters(&self) -> std::collections::BTreeSet<Id> {
        self.0.keys().copied().collect()
    }
}

/// Why a mob's spell didn't begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotCast {
    NoMob,
    Casting,
    NotAllowed,
    NoMana,
}

/// The mob `mob` on `place` begins casting `spell` with `skills`, at
/// `target` (or ahead): the design allowed by its skills, the Mana there,
/// nothing else under way. Everyone who sees it sees it begin.
pub(crate) fn start_mob_cast(
    world: &mut ServerWorld,
    (place, mob): ((SiteId, u32), Id),
    (spell, skills): (Spell, Skills),
    target: Option<Id>,
) -> Result<(), NotCast> {
    let tick = world.action_clock.ticks();
    let me = mob_caster(world, place, mob).ok_or(NotCast::NoMob)?;
    if world.populations.4.casting(mob) {
        return Err(NotCast::Casting);
    }
    if check(&spell, Some(&skills)).is_err() {
        return Err(NotCast::NotAllowed);
    }
    if me.mana < spell_cost(&spell, Some(&skills)) {
        return Err(NotCast::NoMana);
    }
    crate::entities::make_noise(world, place, shared::noise::Source::Spell, me.spot);
    let lands_in = ticks_for(cast_wind_up(Some(&skills)), me.speed);
    let news = CastNews::Begun(beats(&spell));
    world.acted.push(Acted {
        who: mob,
        ability: Ability::Magic,
        target: target.filter(|target| *target != mob),
        lands_in: lands_in as u32,
        ready_in: ticks_for(CAST_COST, me.speed) as u32,
        cancelled: false,
        told: None,
    });
    world.cast_news.push((mob, news));
    let cast = Cast {
        spell,
        next: 0,
        part: 0,
        gathered: Vec::new(),
        centre: None,
        shown: 0,
        mana_back: 0,
        item: None,
        due: tick + lands_in,
        place: Some(place),
        toward: target,
        aimed: Vec::new(),
        forms: Vec::new(),
        flying: Vec::new(),
        landed: Vec::new(),
    };
    let kept = MobCast {
        place,
        cast,
        skills,
        missiles: 0,
    };
    world.populations.4.0.insert(mob, kept);
    debug!("{mob:?} began a spell, landing in {lands_in} ticks");
    Ok(())
}

/// Resolves every mob's step that is due, and flies their missiles on, in
/// every world.
pub(in crate::connections) fn run_mob_casts(clients: &mut [Client], worlds: &mut ServerWorlds) {
    for (id, world) in worlds.iter_mut() {
        run_world_mob_casts(clients, world, Some(id));
    }
}

/// Resolves the mobs' steps that are due in `world` (whose id is `id`).
pub(in crate::connections) fn run_world_mob_casts(
    clients: &mut [Client],
    world: &mut ServerWorld,
    id: Option<shared::world::WorldId>,
) {
    let casters: Vec<Id> = world.populations.4.0.keys().copied().collect();
    for mob in casters {
        run_mob(clients, (world, id), mob);
    }
}

/// Runs the mob `mob`'s spell for as long as something is due this tick,
/// telling everyone who sees it when it is over.
fn run_mob(
    clients: &mut [Client],
    (world, world_id): (&mut ServerWorld, Option<shared::world::WorldId>),
    mob: Id,
) {
    for _ in 0..PASSES {
        let tick = world.action_clock.ticks();
        let casts = &mut world.populations.4.0;
        if !casts.get(&mob).is_some_and(|kept| is_due(&kept.cast, tick)) {
            return;
        }
        let Some(mut kept) = casts.remove(&mob) else {
            return;
        };
        let caster = Caster::of_mob((world, world_id), kept.place, mob, &kept.skills);
        let (cast, more) = match caster {
            Some(caster) => pass(clients, world, &caster, (kept.cast, &mut kept.missiles)),
            None => (None, false),
        };
        let Some(cast) = cast else {
            world.cast_news.push((mob, CastNews::Over));
            return;
        };
        kept.cast = cast;
        world.populations.4.0.insert(mob, kept);
        if !more {
            return;
        }
    }
}
