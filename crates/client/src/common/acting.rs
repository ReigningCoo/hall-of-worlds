//! What a creature in sight is doing with an ability now, for its model to act
//! it out (animation plan PR 3): from the server's `AbilityStarted`, kept on the
//! token's owner (the player or an `Other`) by `animation`, gone once it is
//! over or called off.

mod breathing;

pub use breathing::Breathing;

use bevy::prelude::*;
use shared::ability::Ability;

/// An ability begun: `started`, `lands` and `ready` in seconds of the app's
/// clock (`Time::elapsed_secs`): it winds up until it lands, strikes, and
/// recovers until they can act again. `nth` counts the blows begun in a row,
/// so two weapons take turns. `chained`: it follows straight on from the same
/// ability, still shown (shot after shot), so it begins already raised.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Acting {
    pub ability: Ability,
    pub started: f32,
    pub lands: f32,
    pub ready: f32,
    pub nth: u32,
    pub chained: bool,
}
