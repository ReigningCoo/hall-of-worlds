//! Everyone a spell's step might hit, on the caster's level, on the side
//! the caster sees them on: for a player, other players friends when in
//! their group, otherwise neutral, and mobs enemies when unfriendly to them,
//! otherwise neutral; for a mob, its kin and allies friends, its enemies and
//! players it is unfriendly to enemies.

use shared::combat::Body;
use shared::id::Id;
use shared::spell::{Creature, Side, resistance, will};
use shared::world::WorldId;

use super::super::Client;
use super::caster::{Caster, Who};
use crate::ServerWorld;
use crate::entities::{SpellMob, Viewer, mob_unfriendly_to, mobs_for_spell};
use crate::storage::SiteId;

/// Who is about, by place: `ids[i]` is `creatures[i]`'s; the caster first.
pub(super) struct Present {
    pub ids: Vec<Id>,
    pub creatures: Vec<Creature>,
    /// Which are players, by their place in `clients`.
    pub players: Vec<Option<usize>>,
    /// What each resists harmful magic with (`spell::resistance`).
    pub resistances: Vec<u64>,
    /// What each resists paralysis and illusions with (`spell::will`).
    pub wills: Vec<u64>,
}

/// Whether the mob `id` on `place` is a companion on `player`'s side.
fn sides_with(world: &ServerWorld, place: (SiteId, u32), id: Id, player: Id) -> bool {
    let population = world.populations.0.get(&place);
    let mut mobs = population.into_iter().flat_map(|p| &p.mobs);
    mobs.find(|mob| mob.id == id)
        .is_some_and(|mob| mob.sides_with(player))
}

impl Present {
    /// The place of the creature with this id, if it is here.
    pub fn index_of(&self, id: Id) -> Option<usize> {
        self.ids.iter().position(|one| *one == id)
    }
}

/// Everyone on `place` as `caster` sees them, if the caster is still there;
/// off levels (`None`), a player caster alone, while still off them.
pub(super) fn present(
    clients: &[Client],
    caster: &Caster,
    world: &ServerWorld,
    place: Option<(SiteId, u32)>,
) -> Option<Present> {
    match (caster.who, place) {
        (Who::Player(i), None) => alone(&clients[i], i),
        (Who::Mob(_), None) => None,
        (Who::Player(i), Some(place)) => for_player(clients, i, world, place),
        (Who::Mob(home), Some(place)) => (home == place)
            .then(|| for_mob(clients, caster, world, place))
            .flatten(),
    }
}

/// Whether `client` is on `place` of the world `world`.
fn is_here(client: &Client, world: Option<WorldId>, place: (SiteId, u32)) -> bool {
    !client.gone
        && client.world == world
        && client.visit.as_ref().map(|visit| visit.population()) == Some(place)
}

/// Everyone on `place` as client `caster` sees them: other players friends
/// when in the caster's group, otherwise neutral; mobs enemies when
/// unfriendly to the caster, otherwise neutral.
fn for_player(
    clients: &[Client],
    caster: usize,
    world: &ServerWorld,
    place: (SiteId, u32),
) -> Option<Present> {
    let me = &clients[caster];
    if !is_here(me, me.world, place) {
        return None;
    }
    let mut present = Present {
        ids: vec![me.entity_id()],
        creatures: vec![Creature {
            body: me.body(world)?,
            side: Side::Caster,
        }],
        players: vec![Some(caster)],
        resistances: vec![me.resistance()],
        wills: vec![me.will()],
    };
    for (index, other) in clients.iter().enumerate() {
        let here = index != caster && is_here(other, me.world, place);
        let Some(body) = other.body(world).filter(|_| here) else {
            continue;
        };
        let side = if me.in_group_with(other.entity_id()) {
            Side::Friend
        } else {
            Side::Neutral
        };
        present.add_player((index, other), body, side);
    }
    let viewer = Viewer::Player(me.inventory.creature, me.entity_id());
    for mob in mobs_for_spell(world, place, viewer) {
        present.add_mob(mob);
    }
    Some(present)
}

/// Everyone on `place` as the mob `caster` sees them: its kin and allies
/// friends, its enemies enemies (`entities::Viewer::Mob`); players enemies
/// when it is unfriendly to them, friends when it is a companion on their
/// side (companions plan PR 12: a hireling heals them), otherwise neutral.
fn for_mob(
    clients: &[Client],
    caster: &Caster,
    world: &ServerWorld,
    place: (SiteId, u32),
) -> Option<Present> {
    let mut mobs = mobs_for_spell(world, place, Viewer::Mob(caster.id));
    let me = mobs.iter().position(|mob| mob.id == caster.id)?;
    let me = mobs.remove(me);
    let mut present = Present {
        ids: Vec::new(),
        creatures: Vec::new(),
        players: Vec::new(),
        resistances: Vec::new(),
        wills: Vec::new(),
    };
    present.add_mob(me);
    for (index, other) in clients.iter().enumerate() {
        let Some(body) = (other.body(world)).filter(|_| is_here(other, caster.world, place)) else {
            continue;
        };
        let player = (other.inventory.creature, other.entity_id());
        let side = if sides_with(world, place, caster.id, other.entity_id()) {
            Side::Friend
        } else if mob_unfriendly_to(world, place, caster.id, player) {
            Side::Enemy
        } else {
            Side::Neutral
        };
        present.add_player((index, other), body, side);
    }
    for mob in mobs {
        present.add_mob(mob);
    }
    Some(present)
}

impl Present {
    fn add_player(&mut self, (index, client): (usize, &Client), body: Body, side: Side) {
        self.ids.push(client.entity_id());
        self.creatures.push(Creature { body, side });
        self.players.push(Some(index));
        self.resistances.push(client.resistance());
        self.wills.push(client.will());
    }

    fn add_mob(&mut self, mob: SpellMob) {
        self.ids.push(mob.id);
        self.creatures.push(Creature {
            body: mob.body,
            side: mob.side,
        });
        self.players.push(None);
        self.resistances.push(mob.resistance);
        self.wills.push(mob.will);
    }
}

/// The caster alone, off levels, if they still are.
fn alone(me: &Client, caster: usize) -> Option<Present> {
    if me.gone || me.visit.is_some() {
        return None;
    }
    let body = shared::combat::Body::on(None, shared::spot::Spot::default(), me.size());
    Some(Present {
        ids: vec![me.entity_id()],
        creatures: vec![Creature {
            body,
            side: Side::Caster,
        }],
        players: vec![Some(caster)],
        resistances: vec![me.resistance()],
        wills: vec![me.will()],
    })
}

impl Client {
    /// What the player resists harmful magic with: their Aura, with every
    /// bonus, and their Warding, more under a Warding spell.
    fn resistance(&self) -> u64 {
        resistance(&self.bonused.attributes, Some(&self.sheet.skills)) * self.bonused.resisting
            / 1000
    }

    /// What the player resists paralysis and illusions with: their Will and
    /// their Warding, more under a Warding spell.
    fn will(&self) -> u64 {
        will(&self.bonused.attributes, Some(&self.sheet.skills)) * self.bonused.resisting / 1000
    }
}

#[cfg(test)]
impl Client {
    /// What the player resists harmful magic with now, for tests.
    pub(crate) fn resistance_for_test(&self) -> u64 {
        self.resistance()
    }
}

#[cfg(test)]
mod tests;
