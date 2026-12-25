//! `world.ron` and `server.ron`: a world's and the server's own clocks.

use serde::{Deserialize, Serialize};
use shared::world::{ClockRate, WorldSecret, WorldSeed};

use super::SAVE_FORMAT;

/// The `SAVE_FORMAT` before worlds had secrets.
const FORMAT_BEFORE_SECRETS: u32 = 4;

/// `world.ron`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldSave {
    /// `format_with` its secret.
    pub format: u32,
    /// Never sent to a client.
    pub seed: WorldSeed,
    /// What its hidden places are placed by, beside its seed. Losing it moves
    /// them all. `None` from before new worlds got one, and kept so.
    #[serde(default)]
    pub secret: Option<WorldSecret>,
    /// The world map generator it was made with (`WORLD_MAP_VERSION`).
    pub world_map_version: u32,
    /// Its time when saved: game minutes since it began.
    pub clock: f64,
    /// The server's clock (`ServerSave::clock`) when `clock` was saved: the
    /// world's time has run on since, at `rate`. `None` from before worlds went
    /// by the server's clock, when it stopped while the server was off.
    #[serde(default)]
    pub server_clock: Option<f64>,
    /// How fast its time runs against the server's clock.
    #[serde(default)]
    pub rate: ClockRate,
    /// The action clock when saved, from before the server had one of its own
    /// (`ServerSave::action_ticks`): only read if that isn't saved yet.
    #[serde(default)]
    pub action_ticks: u64,
    /// Bandit camps cleared by their bounty, by chunk (Bestiary plan PR 5).
    #[serde(default)]
    pub cleared_camps: std::collections::BTreeSet<shared::poi::ChunkPos>,
    /// Hirelings hired from town boards: town, building, board day and slot
    /// (companions follow-up PR 2). The day is its expiry: past days are
    /// dropped on loading, as that board is gone.
    #[serde(default)]
    pub hired: std::collections::BTreeSet<(shared::poi::ChunkPos, u16, u64, u8)>,
}

impl WorldSave {
    /// The format to write a world in: one with a secret isn't for older
    /// servers, which would lose it. They can still read any other.
    pub fn format_with(secret: Option<WorldSecret>) -> u32 {
        match secret {
            Some(_) => SAVE_FORMAT,
            None => FORMAT_BEFORE_SECRETS,
        }
    }
}

/// `server.ron`: the server's own clocks, which every world goes by, and
/// whether it is locked down.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ServerSave {
    /// The `SAVE_FORMAT` it was written with.
    pub format: u32,
    /// Real seconds the server has run, not counting pauses (`clock::ServerClock`).
    pub clock: f64,
    /// Ticks of action time (`clock::ActionClock`).
    pub action_ticks: u64,
    /// Whether only accounts with Server Options may play (lockdown), kept
    /// across restarts.
    #[serde(default)]
    pub lockdown: bool,
}
