//! Which of a planet's gates is dark, and relighting it.

use serde::{Deserialize, Serialize};

use super::guards::Guards;
use super::recovery::recovery;
use super::{GateState, PlanetGates, RECOVERY_TICKS, RESPITE_TICKS};
use crate::hall::GateAddress;
use crate::rng::Seed;
use crate::world_gate::WORLD_GATES;

const GATES: u64 = WORLD_GATES as u64;

/// The last time a planet's dark gate was relit: all that is kept of a
/// planet's gates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relit {
    /// Which of its World Gates it was.
    pub entrance: u8,
    /// How many of the planet's gates had been relit before it.
    pub round: u32,
    /// When, in ticks of action time.
    pub at: u64,
}

impl Relit {
    /// When the gate is fully restored.
    pub fn restored_at(self) -> u64 {
        self.at.saturating_add(RECOVERY_TICKS)
    }

    /// When another of the planet's gates goes dark.
    pub fn next_dark_at(self) -> u64 {
        self.restored_at().saturating_add(RESPITE_TICKS)
    }
}

/// Every planet's dark gates on one server. `planet` is always the planet's
/// seed (`GateAddress::seed`), and `relit` what was kept of it, if anything.
#[derive(Clone, Copy)]
pub struct DarkGates {
    seed: Seed,
}

/// Never its seed, which tells every gate that will ever go dark.
impl core::fmt::Debug for DarkGates {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("DarkGates(secret)")
    }
}

impl DarkGates {
    /// From the server's own seed, which must be kept secret and never change.
    pub fn new(server: Seed) -> Self {
        Self {
            seed: server.derive("dark gates"),
        }
    }

    /// How all of a planet's gates are at this time.
    pub fn on_planet(self, planet: u32, relit: Option<Relit>, now: u64) -> PlanetGates {
        let Some(relit) = relit else {
            return PlanetGates::Dark(self.first(planet));
        };
        let entrance = relit.entrance;
        if now < relit.restored_at() {
            let share = recovery(now.saturating_sub(relit.at));
            PlanetGates::Recovering { entrance, share }
        } else if now < relit.next_dark_at() {
            PlanetGates::AllWorking
        } else {
            PlanetGates::Dark(self.after(planet, relit))
        }
    }

    /// How one gate is at this time.
    pub fn state(self, gate: GateAddress, relit: Option<Relit>, now: u64) -> GateState {
        self.on_planet(gate.seed(), relit, now)
            .state(gate.entrance())
    }

    /// Relights a gate: what to keep of its planet from now on. `None` if that
    /// gate isn't dark now.
    pub fn relight(self, gate: GateAddress, relit: Option<Relit>, now: u64) -> Option<Relit> {
        (self.state(gate, relit, now) == GateState::Dark).then(|| Relit {
            entrance: gate.entrance(),
            round: relit.map_or(0, |last| last.round.saturating_add(1)),
            at: now,
        })
    }

    /// Who guards the planet's broken gate at this time, from its going dark
    /// until it is restored, and how many of its gates were relit before that.
    pub fn guards(self, planet: u32, relit: Option<Relit>, now: u64) -> Option<(u32, Guards)> {
        let relit_before = relit.map_or(0, |last| last.round.saturating_add(1));
        let round = match self.on_planet(planet, relit, now) {
            PlanetGates::Dark(_) => relit_before,
            PlanetGates::Recovering { .. } => relit?.round,
            PlanetGates::AllWorking => return None,
        };
        let seed = self.seed.derive("guards");
        let rolls = Seed::new(seed.at(&[planet.into(), round.into()]));
        Some((round, Guards::new(rolls)))
    }

    /// The gate that is dark from the start.
    fn first(self, planet: u32) -> u8 {
        (self.seed.at(&[planet.into(), 0]) % GATES) as u8
    }

    /// The gate that goes dark next: any but the one just restored.
    fn after(self, planet: u32, relit: Relit) -> u8 {
        let round = i64::from(relit.round) + 1;
        let further = 1 + self.seed.at(&[planet.into(), round]) % (GATES - 1);
        ((u64::from(relit.entrance) + further) % GATES) as u8
    }
}
