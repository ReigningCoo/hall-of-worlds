//! Who casts a spell (mob combat abilities plan PR 4): a player, by their
//! place among the clients, or a mob on a level. `Caster` is what every
//! step and effect needs of either, taken afresh for each pass of
//! `run.rs`, so the same pipeline runs for both; what only a player has
//! (being told, practice, the tutorial, finding secret doors) is skipped
//! for a mob.

use shared::behaviour::Member;
use shared::combat::HarmKind;
use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::id::Id;
use shared::protocol::{CastNews, ServerMessage};
use shared::sheet::Attributes;
use shared::skill::Skills;
use shared::world::WorldId;

use super::super::Client;
use super::creatures::Present;
use crate::ServerWorld;
use crate::entities::Harmer;
use crate::storage::SiteId;

/// Who casts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Who {
    /// A player, by their place in `clients`.
    Player(usize),
    /// A mob, on this level (`Visit::population`'s key).
    Mob((SiteId, u32)),
}

/// What a spell needs of whoever casts it, now.
#[derive(Clone, Debug)]
pub(super) struct Caster {
    pub who: Who,
    pub id: Id,
    pub world: Option<WorldId>,
    pub kind: CreatureKind,
    pub skills: Skills,
    /// With every bonus (a player's) or spell (a mob's).
    pub attributes: Attributes,
    pub heading: Heading,
    /// The cell it stands on.
    pub position: (i64, i64),
    /// Its own level's index (a site's level, the wilderness's 0), for harm
    /// it does to mobs.
    pub index: u32,
    /// A mob's race and band; `None` for a player.
    pub member: Option<Member>,
}

impl Caster {
    /// Client `i` casting.
    pub fn of_player(clients: &[Client], i: usize) -> Self {
        let client = &clients[i];
        let visit = client.visit.as_ref();
        Self {
            who: Who::Player(i),
            id: client.entity_id(),
            world: client.world,
            kind: client.inventory.creature,
            skills: client.sheet.skills.clone(),
            attributes: client.bonused.attributes,
            heading: client.heading,
            position: visit.map_or((0, 0), |visit| visit.position()),
            index: visit.map_or(0, |visit| visit.index()),
            member: None,
        }
    }

    /// The mob `id` on `place` of `world` casting with `skills`, if it is
    /// still there.
    pub fn of_mob(
        (world, world_id): (&ServerWorld, Option<WorldId>),
        place: (SiteId, u32),
        id: Id,
        skills: &Skills,
    ) -> Option<Self> {
        let mob = crate::entities::mob_caster(world, place, id)?;
        // The wilderness's live areas are all on its one level.
        let index = match place.0 {
            SiteId::Wilderness => 0,
            _ => place.1,
        };
        Some(Self {
            who: Who::Mob(place),
            id,
            world: world_id,
            kind: mob.kind,
            skills: skills.clone(),
            attributes: mob.attributes,
            heading: mob.heading,
            position: mob.spot.cell(),
            index,
            member: Some(mob.member),
        })
    }

    /// A mob caster turned to face its target, `toward` in `present`, as its
    /// spell's first where goes (a player faces theirs themselves); `None`
    /// for a player, or with no target there.
    pub fn turned(
        &self,
        world: &mut ServerWorld,
        (toward, present): (Option<Id>, &Present),
    ) -> Option<Self> {
        let Who::Mob(place) = self.who else {
            return None;
        };
        let target = present.index_of(toward?)?;
        let to = present.creatures[target].body.at;
        let heading = Heading::towards(present.creatures[0].body.at, to)?;
        crate::entities::turn_mob_to(world, place, self.id, to);
        Some(Self {
            heading,
            ..self.clone()
        })
    }

    /// The caster's place in `clients`, if a player.
    pub fn player(&self) -> Option<usize> {
        match self.who {
            Who::Player(i) => Some(i),
            Who::Mob(_) => None,
        }
    }

    pub fn skills(&self) -> Option<&Skills> {
        Some(&self.skills)
    }

    /// The caster as whoever harms a mob with its spell.
    pub fn harmer(&self) -> Harmer {
        Harmer {
            id: self.id,
            position: self.position,
            kind: self.kind,
            member: self.member,
            struck: None,
            critical: false,
            how: HarmKind::Magic,
        }
    }

    /// The spell harmed someone else: a player caster is fighting from now, as
    /// by any other attack (owner), and told so. Nothing for a mob.
    pub fn in_combat(&self, clients: &mut [Client], tick: u64) {
        if let Some(i) = self.player() {
            let client = &mut clients[i];
            let limits = client.limits(tick);
            client.sheet.vitals.in_combat(limits, tick);
            // So the client knows it is fighting (no changing floors).
            client.send_vitals(tick);
        }
    }

    /// Tells a player caster `message`; a mob hears nothing.
    pub fn tell(&self, clients: &mut [Client], message: &ServerMessage) {
        if let Some(i) = self.player() {
            clients[i].link.send(message);
        }
    }

    /// The cast's gestures: told to a player caster at once, and kept for
    /// everyone who sees the caster (`entities::sync`).
    pub fn tell_cast(&self, clients: &mut [Client], world: &mut ServerWorld, news: CastNews) {
        match self.who {
            Who::Player(i) => clients[i].tell_cast(news),
            Who::Mob(_) => world.cast_news.push((self.id, news)),
        }
    }
}
