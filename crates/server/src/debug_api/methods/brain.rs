//! `server.brain`: a mob's brain as it last thought (`entities::brain`).

use bevy::prelude::*;
use serde::Deserialize;
use shared::id::Id;

use super::super::{BrpResult, Value, params, refused};
use super::worlds::{WorldParams, chosen};
use crate::ServerWorlds;
use crate::entities::brain_report;

#[derive(Deserialize)]
pub(super) struct BrainParams {
    /// The mob, by its id (`server.mobs` lists them).
    mob: Id,
    #[serde(flatten)]
    world: WorldParams,
}

/// `server.brain { "mob": "<id>", "world": id }`: what the mob thinks as
/// (and whether a trained brain or the hand-written scores choose for it),
/// its personality and cunning, every input by name, its brain's score for
/// each intention, and its options as last scored.
pub(super) fn brain(In(request): In<Option<Value>>, worlds: Res<ServerWorlds>) -> BrpResult {
    let BrainParams { mob, world } = params(request)?;
    let world = chosen(&worlds, world)?;
    brain_report(world, mob).ok_or_else(|| refused(format!("no mob {mob:?} on a level in use")))
}
