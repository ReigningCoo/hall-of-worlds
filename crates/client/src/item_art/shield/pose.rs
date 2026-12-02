//! A shield away from the hand: slung on the back (shields plan PR 6), drawn
//! on creature models (`slung_on`), and lying or standing on the ground (PR
//! 8, `placed_shield_pieces`: standing, as `ground` draws one set down).

use bevy::prelude::*;
use shared::body::Layout;
use shared::item::Quality;
use shared::shield::ShieldForm;

use super::{ShieldLook, held};
use crate::item_art::Look;
use crate::item_art::armour::set::Coloured;
use crate::item_art::tool::ToolPiece;

/// How a shield is set on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::item_art) enum ShieldPose {
    /// Flat on its back, face up.
    #[cfg_attr(not(test), allow(dead_code))]
    Lying,
    /// Standing on its lower edge, face forwards (+z), propped back a little.
    Standing,
}

/// How far a standing shield leans back.
const PROPPED: f32 = 0.2;

/// A shield on the ground, in millimetres, its lowest point on y = 0 and
/// the middle of its bounds over the origin.
pub(in crate::item_art) fn shield_pieces(
    look: &ShieldLook,
    quality: Option<Quality>,
    pose: ShieldPose,
) -> Vec<ToolPiece> {
    let turn = match pose {
        ShieldPose::Lying => Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        ShieldPose::Standing => Quat::from_rotation_x(-PROPPED),
    };
    let mut pieces = turned(held(look, quality).pieces, turn);
    let (low, high) = bounds(&pieces);
    let shift = Vec3::new(-(low.x + high.x) / 2.0, -low.y, -(low.z + high.z) / 2.0);
    move_by(&mut pieces, shift);
    (pieces.into_iter())
        .map(|(triangles, material)| {
            let colour = material.base_color.to_linear();
            ToolPiece {
                mesh: crate::item_art::body::mesh_of(&triangles),
                place: Transform::IDENTITY,
                colour: Vec3::new(colour.red, colour.green, colour.blue),
            }
        })
        .collect()
}

/// A shield standing on the ground as set down (shields plan PR 8), face
/// forwards (+z) and propped back a little, in millimetres, its lowest point
/// on y = 0 and its middle over the origin; at its ordinary size.
pub fn placed_shield_pieces(form: &ShieldForm, quality: Option<Quality>) -> Vec<ToolPiece> {
    let shape = form.shape();
    let look = ShieldLook::new(form, (shape.width, shape.height));
    shield_pieces(&look, quality, ShieldPose::Standing)
}

/// A shield slung on the back of this body (a taur's upper body's), in
/// millimetres on it: face out behind, its middle at the chest's height, its
/// grip side against the back.
pub(in crate::item_art) fn slung_pieces(
    layout: &Layout,
    look: &ShieldLook,
    quality: Option<Quality>,
) -> Coloured {
    let body = layout.upper_body().unwrap_or(*layout);
    let spine = body.spine;
    let [x, y, z] = spine.at(spine.chest.along).map(|v| v as f32);
    let back = z - spine.chest.half.1 as f32 - 15.0;
    // Face out behind, its top tipped a little away from the head.
    let turn = Quat::from_rotation_x(-0.1) * Quat::from_rotation_y(std::f32::consts::PI);
    let mut pieces = turned(held(look, quality).pieces, turn);
    let (low, high) = bounds(&pieces);
    let middle = (low + high) / 2.0;
    move_by(
        &mut pieces,
        Vec3::new(x - middle.x, y - middle.y, back - high.z),
    );
    pieces
}

/// Every shield slung among these looks on the back of this body: one, as
/// only one goes there.
pub(in crate::item_art) fn slung_on(layout: &Layout, worn: &[Look]) -> Coloured {
    (worn.iter())
        .find_map(|look| match look {
            Look::Shield { shield, quality } if shield.slung => {
                Some(slung_pieces(layout, shield, *quality))
            }
            _ => None,
        })
        .unwrap_or_default()
}

fn turned(pieces: Coloured, turn: Quat) -> Coloured {
    (pieces.into_iter())
        .map(|(triangles, material)| {
            let triangles = triangles.into_iter().map(|t| t.map(|p| turn * p)).collect();
            (triangles, material)
        })
        .collect()
}

fn move_by(pieces: &mut Coloured, by: Vec3) {
    for point in pieces
        .iter_mut()
        .flat_map(|(triangles, _)| triangles.iter_mut().flatten())
    {
        *point += by;
    }
}

/// The lowest and highest corners of everything.
pub(in crate::item_art) fn bounds(pieces: &Coloured) -> (Vec3, Vec3) {
    (pieces
        .iter()
        .flat_map(|(triangles, _)| triangles.iter().flatten()))
    .fold((Vec3::MAX, Vec3::MIN), |(low, high), point| {
        (low.min(*point), high.max(*point))
    })
}
