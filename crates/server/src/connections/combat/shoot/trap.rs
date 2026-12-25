//! Arrow traps' shots (traps plan PR 8): each arrow flies with mobs' shots
//! (`mob.rs`), meeting the first creature in its way whoever it is, as if a
//! median person had loosed it, with no race or band; what is left of it
//! stays in whoever it met or falls, as loot (`stop.rs`). It is heard.

use shared::combat::Shot;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::Item;
use shared::noise::Source;
use shared::protocol::ShotId;
use shared::ranged::Flight;
use shared::sheet::Attributes;

use super::mob::MobFlight;
use super::{InFlight, Way};
use crate::ServerWorld;
use crate::entities::make_noise;
use crate::storage::SiteId;

/// One arrow a trap looses.
pub(crate) struct TrapShot {
    /// Who it counts as from: the trap's setter, or the trap.
    pub(crate) by: Id,
    pub(crate) item: Item,
    pub(crate) flight: Flight,
    pub(crate) shot: Shot,
}

/// `shot` leaves on the population on `place`, flying from the next tick.
pub(crate) fn loose_trap_shot(world: &mut ServerWorld, place: (SiteId, u32), shot: TrapShot) {
    let tick = world.action_clock.ticks();
    make_noise(world, place, Source::Shot, shot.flight.from);
    let here = match place.0 {
        SiteId::Wilderness => 0,
        _ => place.1,
    };
    let shots = &mut world.populations.2;
    let id = ShotId {
        shooter: shot.by,
        number: shots.shots,
    };
    shots.shots = shots.shots.wrapping_add(1);
    shots.flying.push(MobFlight {
        flight: InFlight {
            id,
            flight: shot.flight,
            item: shot.item,
            shot: shot.shot,
            world: None,
            place,
            here,
            ground: place.0,
            launched: tick,
            along: 0,
            told: false,
            watching: Vec::new(),
            way: Way::Out,
        },
        kind: CreatureKind::Human,
        attributes: Attributes::all(100),
        skills: None,
        member: None,
    });
}
