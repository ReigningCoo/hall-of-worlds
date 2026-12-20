//! The weather on the player's level (fog plan PR 3): for
//! `ServerMessage::Weather`.

use serde::{Deserialize, Serialize};

use crate::fog::FogDensity;

/// The weather over a level's outside cells, worked out by the server from
/// the level's place on the world map (`weather::Outdoors`): told on entering
/// a level and whenever it changes, at most once a game minute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelWeather {
    /// The outdoor fog (`dungeon::Level::outdoor_fog`).
    pub fog: FogDensity,
    /// Whether snow lies (`dungeon::Level::snow_lies`).
    pub snow_lies: bool,
    /// Whether rain, sleet, snow or hail falls (below the cloud base).
    pub precipitates: bool,
}
