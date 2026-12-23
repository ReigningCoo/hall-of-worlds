//! Creatures standing in lamps' light (shadows plan PR 7), for `radiance`:
//! where each one drawn stands, how wide it is and how much light it keeps
//! back. Only creatures the player is shown, so no shadow gives a hidden one
//! away; none for bodies, swimmers or flyers over the light, and little or
//! none for animals too low to stand in a lamp's way. For the look alone:
//! sight and the cell light never ask.
//!
//! Each fades in and out as it comes into view or goes, so a shadow across
//! the floor never pops.

use bevy::ecs::schedule::SystemSet;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::flight::Flight;
use shared::swim::swims;

use super::super::CELL_SIZE;
use crate::common::{DrawnGround, Flies, Lying, Other, SmoothPosition, TokenModel};
use crate::view3d::{MODEL_SCALE, TokenView};

/// A creature no taller than the first, in cells, keeps no light back; one as
/// tall as the second keeps all of it back that it can.
const LOW: f32 = 0.35;
const TALL: f32 = 0.7;

/// A body's width as a share of the circle it stands on.
const BODY: f32 = 0.75;

/// How long a shadow takes to come or go, in seconds (with Reduce Motion too:
/// it would flash otherwise).
const FADE: f32 = 0.25;

/// A creature in the light: where (world `x`, `z`), its radius in world
/// units, and how much light it keeps back, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passer {
    pub at: Vec2,
    pub radius: f32,
    pub strength: f32,
}

/// Every creature standing in the light this frame.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct LampPassers(pub Vec<Passer>);

/// When `LampPassers` is up to date.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PassersPlaced;

type Creature = (
    &'static SmoothPosition,
    &'static TokenModel,
    Option<&'static Flies>,
    Option<&'static Other>,
    Has<Lying>,
);

/// Follows the creatures shown.
pub(super) fn follow_passers(
    (ground, time): (Res<DrawnGround>, Res<Time>),
    tokens: Query<(&TokenView, &Visibility)>,
    creatures: Query<Creature>,
    mut passers: ResMut<LampPassers>,
    mut known: Local<HashMap<Entity, Passer>>,
) {
    let step = time.delta_secs() / FADE;
    let mut going = std::mem::take(&mut *known);
    // Hidden on cells no one sees (`showing::hide_unseen_tokens`).
    for (view, _) in tokens.iter().filter(|it| *it.1 != Visibility::Hidden) {
        let Ok((at, model, flies, other, lying)) = creatures.get(view.owner) else {
            continue;
        };
        let under = lying || other.is_some_and(|other| swims(other.kind));
        let wanted = match under {
            true => 0.0,
            false => keeps_back(
                model.0.height * MODEL_SCALE / CELL_SIZE,
                flies.map(|it| it.0),
            ),
        };
        let was = going.remove(&view.owner).map_or(0.0, |it| it.strength);
        let passer = Passer {
            at: ground.origin.cells(at.x, at.y) * CELL_SIZE,
            radius: view.radius() * BODY,
            strength: eased(was, wanted, step),
        };
        known.insert(view.owner, passer);
    }
    for (owner, passer) in going {
        let strength = eased(passer.strength, 0.0, step);
        if strength > 0.0 {
            known.insert(owner, Passer { strength, ..passer });
        }
    }
    let found = known.values().copied().filter(|it| it.strength > 0.0);
    passers.set_if_neq(LampPassers(found.collect()));
}

/// How much light a creature `height` cells tall keeps back.
fn keeps_back(height: f32, flight: Option<Flight>) -> f32 {
    match flight {
        Some(Flight::Low | Flight::High) => 0.0,
        None | Some(Flight::Landed) => ((height - LOW) / (TALL - LOW)).clamp(0.0, 1.0),
    }
}

/// `was` moved at most `step` towards `wanted`.
fn eased(was: f32, wanted: f32, step: f32) -> f32 {
    was + (wanted - was).clamp(-step, step)
}

#[cfg(test)]
mod tests;
