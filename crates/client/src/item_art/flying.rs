//! Ammunition and thrown things as models of their own (ranged weapons plan
//! PR 6), for the maps to draw in flight and lying on the ground: the pieces
//! the item's picture or held model is built from, in millimetres, point (or
//! top) along +y, their middle at the origin.

use bevy::prelude::*;
use shared::item::Item;

use super::look::Look;
use super::tool::ToolPiece;

/// What flies when `item` is shot or thrown, or lies where it fell: an
/// arrow, a bolt, shot, or a thrown club or blade. Empty for anything else.
pub fn flying_pieces(item: &Item) -> Vec<ToolPiece> {
    let coloured = match super::look_of(item) {
        Some(Look::Ammo(look)) => super::ranged::ammo_pieces(&look),
        Some(look) => match super::held::held_of(&look) {
            Some(held) => held.pieces,
            None => Vec::new(),
        },
        None => Vec::new(),
    };
    let (low, high) = (coloured
        .iter()
        .flat_map(|(triangles, _)| triangles.iter().flatten()))
    .fold((Vec3::MAX, Vec3::MIN), |(low, high), point| {
        (low.min(*point), high.max(*point))
    });
    let middle = (low + high) / 2.0;
    (coloured.into_iter())
        .map(|(triangles, material)| {
            let colour = material.base_color.to_linear();
            ToolPiece {
                mesh: super::body::mesh_of(&triangles),
                place: Transform::from_translation(-middle),
                colour: Vec3::new(colour.red, colour.green, colour.blue),
            }
        })
        .collect()
}
