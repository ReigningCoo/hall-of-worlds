//! Whether the player is sneaking or searching (`shared::ability::Ability::Sneak`
//! and `Search`, and Detect Traps: toggles that turn each other off).

use bevy::prelude::*;

/// Whether the player sneaks, as the server last said: `abilities` keeps it
/// (turned on and off from the action bar), `player` paces steps on levels by
/// it (`shared::energy::sneak_step_energy`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sneaking(pub bool);

/// Whether the player searches, as the server last said (hidden pois plan
/// PR 3): `abilities` keeps it, `player` paces steps by it (on levels as
/// sneaking does, twice as long on the world map).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Searching(pub bool);

/// Whether the player looks for traps with Detect Traps turned on, as the
/// server last said (traps plan PR 6): `abilities` keeps it, `player` paces
/// steps on levels by it as sneaking does.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DetectingTraps(pub bool);

/// Whether a mob is Alert to or Aware of the player, as the server says
/// (`ServerMessage::MobAlert`, mob behaviour plan PR 7): `sneak_eye` keeps it,
/// and the eye opens wide.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MobAlert(pub bool);
