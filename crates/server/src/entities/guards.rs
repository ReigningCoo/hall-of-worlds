//! The void guards of a planet's dark gate, about in the wilderness round it
//! (endgame; who they are is `shared::dark_gate::Guards`'). They belong to
//! the gate, which keeps who has fallen (`GateStore::guards`), not to the
//! land: made at their posts when a live area takes the gate in, kept with
//! the ground they stand on as any wild mob, and coming back out of the gate
//! only while it is dark and nobody sees. Once it is restored, or nobody near
//! is held back by dark gates, those left walk into it.

mod leave;
mod make;
mod nature;
mod near;

pub(super) use nature::rouse;

use shared::dark_gate::PlanetGates;
use shared::facing::Heading;
use shared::hall::GateAddress;

use crate::ServerWorld;
use crate::connections::Client;

/// What makes a mob a gate's guard (`Mob::guard`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GateGuard {
    /// Which of the planet's World Gates it guards.
    entrance: u8,
    /// Which of the gate's guards it is: 0 is the boss.
    slot: u32,
    /// The cell it keeps to, and the way it watches from it.
    post: (i64, i64),
    watches: Heading,
    /// One of them was harmed since it last stood calm at its post: it goes
    /// further after whoever did it.
    roused: bool,
    /// On its way into the gate, done with guarding.
    leaving: bool,
    /// In the gate, and gone at this tick.
    gone_at: Option<u64>,
}

impl GateGuard {
    /// Its post is `cells` further along: counted on another copy of the
    /// planet (`wild::turned`).
    pub(super) fn shift(&mut self, cells: i64) {
        self.post.0 += cells;
    }
}

/// Whether the guards of this world's broken gate are about now, for whoever is
/// near it.
pub(crate) fn guards_about(world: &ServerWorld) -> bool {
    let mobs = world.populations.0.values().flat_map(|here| &here.mobs);
    let mut guards = mobs.filter_map(|mob| mob.guard.as_ref());
    guards.any(|guard| !guard.leaving)
}

/// Every tick, once the live areas are worked out: sees off guards whose gate
/// needs them no more, and brings those it lacks.
pub(super) fn mind_guards(clients: &[Client], world: &mut ServerWorld) {
    let taken = world.wilderness.areas.lately_taken();
    if world.wilderness.areas.none() {
        return;
    }
    let Some(planet) = GateAddress::for_world(world.seed, 0).map(GateAddress::seed) else {
        return;
    };
    let gates = world.dark_gates.on_planet(planet);
    let broken = match gates {
        PlanetGates::Dark(entrance) | PlanetGates::Recovering { entrance, .. } => Some(entrance),
        PlanetGates::AllWorking => None,
    };
    leave::see_off(clients, world, broken);
    if let Some(entrance) = broken {
        let dark = matches!(gates, PlanetGates::Dark(_));
        make::bring(clients, world, (planet, entrance, dark), &taken);
    }
}

#[cfg(test)]
mod tests;
