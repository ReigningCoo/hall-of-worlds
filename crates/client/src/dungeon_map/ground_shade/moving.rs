//! The patches under creatures and bodies: laid again each frame one of them
//! moves, in a small mesh of their own.

use bevy::prelude::*;
use shared::flight::Flight;

use super::super::CELL_SIZE;
use super::drape::{Land, drape};
use super::mesh::{ShadePart, show};
use super::patch::{FOOT, Patch};
use crate::common::{
    CurrentDungeon, DrawnGround, Facing, Flies, HallBend, Lying, SmoothPosition, Token, Vanishing,
};
use crate::view3d::TokenView;

/// How far a standing creature's patch reaches past its circle, in cells.
const PAST_BASE: f32 = 0.35;

/// A body's half length and half width, as shares of its circle's radius.
const BODY: Vec2 = Vec2::new(1.2, 0.4);

/// Whose token it is: how it is drawn, where it is, and how it lies, flies or
/// goes.
type Creature = (
    &'static Token,
    &'static SmoothPosition,
    Option<&'static Flies>,
    Option<(&'static Lying, &'static Facing)>,
    Option<&'static Vanishing>,
);

/// Builds the mesh again when any patch, the cells or the ground changed.
pub(super) fn draw_moving_shades(
    (dungeon, ground, bend): (Res<CurrentDungeon>, Res<DrawnGround>, Res<HallBend>),
    time: Res<Time>,
    tokens: Query<(&TokenView, &Visibility), Without<ShadePart<true>>>,
    creatures: Query<Creature>,
    part: Single<(&Mesh3d, &mut Visibility), With<ShadePart<true>>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut was: Local<Vec<Patch>>,
) {
    let now = time.elapsed_secs();
    let patches: Vec<Patch> = (tokens.iter())
        // Hidden on cells no one sees (`showing::hide_unseen_tokens`).
        .filter(|(_, shown)| **shown != Visibility::Hidden)
        .filter_map(|(view, _)| {
            let (token, at, flies, lying, vanishing) = creatures.get(view.owner).ok()?;
            let middle = ground.origin.cells(at.x, at.y);
            let radius = view.radius() / CELL_SIZE;
            let patch = match lying {
                Some((lying, facing)) => {
                    let along = Vec2::from_angle(facing.0.radians());
                    body_patch(middle, radius, along, lying.fallen(now))
                }
                None if !token.standing => return None,
                None => standing_patch(middle, radius, flies.map(|flies| flies.0)),
            };
            let left = vanishing.map_or(1.0, |vanishing| vanishing.left(now).unwrap_or(0.0));
            Some(Patch {
                dark: patch.dark * left,
                ..patch
            })
        })
        .collect();
    let changed = dungeon.is_changed() || ground.is_changed() || bend.is_changed();
    if *was == patches && !changed {
        return;
    }
    let land = Land {
        dungeon: &dungeon,
        ground: &ground,
        bend: &bend,
    };
    let mut corners = Vec::new();
    for patch in &patches {
        drape(patch, &land, &mut corners);
    }
    show(part.into_inner(), &mut meshes, &corners);
    *was = patches;
}

/// Under a creature on its feet; wider and fainter under one flying.
fn standing_patch(middle: Vec2, radius: f32, flight: Option<Flight>) -> Patch {
    let (wider, dark) = match flight {
        None | Some(Flight::Landed) => (1.0, FOOT),
        Some(Flight::Low) => (1.15, FOOT * 0.75),
        Some(Flight::High) => (1.4, FOOT * 0.45),
    };
    Patch::round(middle, radius * wider, PAST_BASE * wider, dark)
}

/// Under a body lying along `along`, `fallen` of the way down.
fn body_patch(middle: Vec2, radius: f32, along: Vec2, fallen: f32) -> Patch {
    // Round as it stands, growing long as it falls.
    let half = BODY * radius * fallen;
    let soft = (radius + PAST_BASE).lerp(radius * 0.45 + PAST_BASE * 0.5, fallen);
    Patch {
        along,
        ..Patch::block(middle, half, soft, FOOT)
    }
}

#[cfg(test)]
mod tests;
