//! Every planet's gates on this server, as they are now.

use std::sync::{Arc, Mutex, MutexGuard};

use shared::dark_gate::{DarkGates, GateState, PlanetGates, Relit};
use shared::hall::GateAddress;
use shared::rng::Seed;
use shared::rune::{BeyondKey, TriedKey};

use super::secret::server_seed;
use crate::clock::ActionClock;
use crate::storage::{GatesSave, Storage};

/// Which gates are broken. Cloning it gives another handle on the same store,
/// which every world has (`Arc` shares one value, `Mutex` lets them change it).
#[derive(Clone)]
pub(crate) struct GateStore(Arc<Inner>);

struct Inner {
    gates: DarkGates,
    beyond: BeyondKey,
    clock: ActionClock,
    storage: Storage,
    kept: Mutex<GatesSave>,
}

impl GateStore {
    /// The server's, as saved in `storage`, going by `clock`.
    pub fn load(storage: &Storage, clock: ActionClock) -> Result<Self, String> {
        let kept = storage.load_relit()?;
        Ok(Self::new(
            server_seed(storage)?,
            clock,
            storage.clone(),
            kept,
        ))
    }

    /// One that is never saved, with the seed tests go by.
    pub fn unsaved(clock: ActionClock) -> Self {
        Self::new(Seed::new(0), clock, Storage::none(), GatesSave::default())
    }

    fn new(seed: Seed, clock: ActionClock, storage: Storage, kept: GatesSave) -> Self {
        Self(Arc::new(Inner {
            gates: DarkGates::new(seed),
            beyond: BeyondKey::new(seed),
            clock,
            storage,
            kept: Mutex::new(kept),
        }))
    }

    pub(super) fn kept(&self) -> MutexGuard<'_, GatesSave> {
        self.0.kept.lock().expect("never poisoned")
    }

    /// The time gates go by: action time, and what dev tools have skipped.
    pub(super) fn now(&self, kept: &GatesSave) -> u64 {
        self.0.clock.ticks().saturating_add(kept.skipped)
    }

    pub(super) fn gates(&self) -> DarkGates {
        self.0.gates
    }

    pub(super) fn save(&self, kept: &GatesSave) {
        self.0.storage.save_relit(kept);
    }

    /// How the gates of the planet of this seed (`GateAddress::seed`) are.
    pub fn on_planet(&self, planet: u32) -> PlanetGates {
        let kept = self.kept();
        let relit = kept.relit.get(&planet).copied();
        self.0.gates.on_planet(planet, relit, self.now(&kept))
    }

    pub fn state(&self, gate: GateAddress) -> GateState {
        self.on_planet(gate.seed()).state(gate.entrance())
    }

    /// The last time a gate of this planet was relit, if ever.
    pub fn last_relit(&self, planet: u32) -> Option<Relit> {
        self.kept().relit.get(&planet).copied()
    }

    /// Whether these runes are this server's key to what lies beyond the Hall.
    pub(super) fn is_key(&self, tried: TriedKey) -> bool {
        self.0.beyond.is(tried)
    }

    /// Relights a gate for everyone, saved at once. Whether it was dark.
    pub fn relight(&self, gate: GateAddress) -> bool {
        let mut kept = self.kept();
        let last = kept.relit.get(&gate.seed()).copied();
        let now = self.now(&kept);
        let Some(relit) = self.0.gates.relight(gate, last, now) else {
            return false;
        };
        kept.relit.insert(gate.seed(), relit);
        self.0.storage.save_relit(&kept);
        true
    }

    /// Developer tools: every gate is as it would be this many ticks later.
    pub fn skip(&self, ticks: u32) {
        let mut kept = self.kept();
        kept.skipped = kept.skipped.saturating_add(ticks.into());
        self.0.storage.save_relit(&kept);
    }
}
